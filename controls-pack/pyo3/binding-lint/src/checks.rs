use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Fields, FnArg, ImplItem, Item, ItemImpl, Pat, Signature, Type};

/// One source file that parsed.
pub struct File {
    path: PathBuf,
    text: String,
    tree: syn::File,
}

impl File {
    pub fn read(path: PathBuf) -> Result<Self, Problem> {
        let text = std::fs::read_to_string(&path).map_err(|source| Problem::Read { path: path.clone(), source })?;
        match syn::parse_file(&text) {
            Ok(tree) => Ok(File { path, text, tree }),
            Err(source) => Err(Problem::Parse { path, source }),
        }
    }
}

/// Why a verdict could not be given.
#[derive(Debug, thiserror::Error)]
pub enum Problem {
    #[error("--core needs the name of a crate, --no-python a folder")]
    OptionWithoutValue,
    #[error("no Rust file given")]
    NothingToRead,
    #[error("{}: {source}", path.display())]
    Read { path: PathBuf, source: std::io::Error },
    #[error("{}: {source}", path.display())]
    Parse { path: PathBuf, source: syn::Error },
}

pub struct Finding {
    place: String,
    line: usize,
    check: &'static str,
    message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}: {}", self.place, self.line, self.check, self.message)
    }
}

struct Report<'a> {
    file: &'a File,
    found: Vec<Finding>,
}

impl Report<'_> {
    fn add(&mut self, at: Span, check: &'static str, message: String) {
        let line = at.start().line;
        let marker = format!("// allow[{check}]: ");
        let lines = self.file.text.lines().skip(line.saturating_sub(2)).take(if line > 1 { 2 } else { 1 });
        let allowed = lines.filter_map(|l| l.split_once(&marker)).any(|(_, reason)| !reason.trim().is_empty());
        if !allowed {
            let place = self.file.path.display().to_string().replace('\\', "/");
            self.found.push(Finding { place, line, check, message });
        }
    }
}

/// The identifiers in some tokens, at any depth.
fn idents(tokens: TokenStream, into: &mut Vec<String>) {
    for t in tokens {
        match t {
            TokenTree::Ident(i) => into.push(i.to_string()),
            TokenTree::Group(g) => idents(g.stream(), into),
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

fn words(of: &impl ToTokens) -> Vec<String> {
    let mut all = Vec::new();
    idents(of.to_token_stream(), &mut all);
    all
}

/// The attribute `name`, also as `pyo3::name` and inside `cfg_attr(..., name)`.
fn attribute<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
    attrs.iter().find(|a| {
        let last = a.path().segments.last().is_some_and(|s| s.ident == name);
        last || (a.path().is_ident("cfg_attr") && words(a).iter().any(|w| w == name))
    })
}

pub fn all(files: &[File], core: &[String]) -> Vec<Finding> {
    let world = World::read(files);
    let mut found = Vec::new();
    for file in files {
        let report = Report { file, found: Vec::new() };
        let mut v = Walk { report, world: &world, core, boundary: false, detached: 0, installed: 0 };
        v.visit_file(&file.tree);
        found.append(&mut v.report.found);
    }
    found.sort_by(|a, b| (&a.place, a.line, a.check).cmp(&(&b.place, b.line, b.check)));
    found
}

/// What one file has to know about the others.
#[derive(Default)]
struct World {
    /// Types of this crate that own a reference into Python, or that may: a boxed trait object can hold anything.
    holders: BTreeSet<String>,
    /// For each class, the names used in its `__traverse__` and in its `__clear__`.
    traverse: BTreeMap<String, Vec<String>>,
    clear: BTreeMap<String, Vec<String>>,
    /// Every name that a `#[pymodule]` mentions.
    exported: BTreeSet<String>,
    /// Types of this crate that hold threads: a runtime or a pool, at any depth.
    pools: BTreeSet<String>,
    /// Classes with a method that says how to pickle them, and classes inside a `#[pymodule]`, which names their module.
    pickled: BTreeSet<String>,
    placed: BTreeSet<String>,
}

/// Types that hold threads which a fork does not copy. `ProcessOwned` asks for the process first.
const POOLS: [&str; 6] = ["Runtime", "ThreadPool", "Handle", "Reactor", "JoinHandle", "OwnedHandle"];
const PICKLES: [&str; 5] = ["__getnewargs__", "__getnewargs_ex__", "__reduce__", "__reduce_ex__", "__getstate__"];

/// Python types that hold no reference, so no cycle runs through them.
const LEAVES: [&str; 8] = ["PyInt", "PyBytes", "PyString", "PyFloat", "PyBool", "PyComplex", "PyByteArray", "PyRange"];

/// The names in a type, without each `Py<Leaf>`.
fn owned_words(of: &impl ToTokens) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for word in words(of) {
        if LEAVES.contains(&word.as_str()) {
            let py = all.iter().rposition(|w| w == "Py");
            if let Some(at) = py.filter(|at| all.iter().skip(at + 1).all(|w| w == "pyo3" || w == "types")) {
                all.truncate(at);
            }
        } else {
            all.push(word);
        }
    }
    all
}

impl World {
    fn read(files: &[File]) -> Self {
        let mut types: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut world = World::default();
        let mut todo: Vec<&Item> = files.iter().flat_map(|f| &f.tree.items).collect();
        while let Some(item) = todo.pop() {
            match item {
                Item::Struct(s) => drop(types.insert(s.ident.to_string(), owned_words(&s.fields))),
                Item::Enum(e) => drop(types.insert(e.ident.to_string(), owned_words(&e.variants))),
                Item::Type(t) => drop(types.insert(t.ident.to_string(), owned_words(&t.ty))),
                Item::Impl(i) => world.read_impl(i),
                Item::Fn(f) if attribute(&f.attrs, "pymodule").is_some() => world.exported.extend(words(&f.block)),
                Item::Mod(m) => {
                    if attribute(&m.attrs, "pymodule").is_some() {
                        world.placed.extend(m.content.iter().flat_map(|(_, items)| items).filter_map(class_name));
                        world.exported.extend(words(m));
                    }
                    todo.extend(m.content.iter().flat_map(|(_, items)| items));
                }
                _ => {}
            }
        }
        loop {
            let before = world.holders.len() + world.pools.len();
            for (name, inside) in &types {
                if inside.iter().any(|w| world.holds_python(w)) {
                    world.holders.insert(name.clone());
                }
                if world.holds_threads(inside) {
                    world.pools.insert(name.clone());
                }
            }
            if world.holders.len() + world.pools.len() == before {
                return world;
            }
        }
    }

    fn holds_python(&self, word: &str) -> bool {
        matches!(word, "Py" | "PyObject" | "dyn") || self.holders.contains(word)
    }

    fn holds_threads(&self, inside: &[String]) -> bool {
        let one = |w: &String| POOLS.contains(&w.as_str()) || self.pools.contains(w);
        !inside.iter().any(|w| w == "ProcessOwned") && inside.iter().any(one)
    }

    fn read_impl(&mut self, i: &ItemImpl) {
        if attribute(&i.attrs, "pymethods").is_none() {
            return;
        }
        let class = class_of(i);
        for item in &i.items {
            if let ImplItem::Fn(f) = item {
                if PICKLES.iter().any(|p| f.sig.ident == p) {
                    self.pickled.insert(class.clone());
                }
                let into = match f.sig.ident.to_string().as_str() {
                    "__traverse__" => &mut self.traverse,
                    "__clear__" => &mut self.clear,
                    _ => continue,
                };
                into.insert(class.clone(), words(&f.block));
            }
        }
    }
}

fn class_name(item: &Item) -> Option<String> {
    match item {
        Item::Struct(s) => Some(s.ident.to_string()),
        Item::Enum(e) => Some(e.ident.to_string()),
        _ => None,
    }
}

fn class_of(i: &ItemImpl) -> String {
    match &*i.self_ty {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default(),
        _ => String::new(),
    }
}

struct Walk<'a> {
    report: Report<'a>,
    world: &'a World,
    core: &'a [String],
    /// Inside a function that Python calls.
    boundary: bool,
    /// How many `detach` closures are around the expression.
    detached: usize,
    /// How many `pool.install` closures are around the expression.
    installed: usize,
}

const UNTYPED: [&str; 9] =
    ["PyAny", "PyDict", "PyList", "PyTuple", "PySet", "PyMapping", "PySequence", "PyIterator", "PyObject"];
const NUMBERS: [&str; 14] =
    ["f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];
const GENERIC: [&str; 5] = ["PyRuntimeError", "PyException", "PyValueError", "PyBaseException", "PyOSError"];

struct Field {
    name: String,
    at: Span,
    words: Vec<String>,
}

fn fields(of: &Fields) -> Vec<Field> {
    let name = |i: usize, f: &syn::Field| f.ident.as_ref().map_or_else(|| i.to_string(), ToString::to_string);
    of.iter().enumerate().map(|(i, f)| Field { name: name(i, f), at: f.span(), words: owned_words(&f.ty) }).collect()
}

impl Walk<'_> {
    /// `#[pyclass]`: R:a-pyclass-borrow-is-checked-at-runtime, R:a-pyclass-holding-python-objects-traverses-them.
    fn class(&mut self, attrs: &[Attribute], name: &syn::Ident, fields: &[Field]) {
        let Some(attr) = attribute(attrs, "pyclass") else { return };
        if !words(attr).iter().any(|w| w == "frozen") {
            let message =
                format!("{name}: Python can hold two references to it, so a borrow can fail: pyclass(frozen)");
            self.report.add(name.span(), "pyclass-not-frozen", message);
        }
        if words(attr).iter().any(|w| w == "unsendable") {
            let message =
                format!("{name}: unsendable lets a RefCell in, and its borrow fails at run time in the same way");
            self.report.add(name.span(), "pyclass-not-frozen", message);
        }
        let class = name.to_string();
        let said = words(attr);
        if !said.iter().any(|w| w == "module") && !self.world.placed.contains(&class) {
            let message = format!("{name} calls itself builtins.{name}, so no pickle of it loads: pyclass(module = \"..\")");
            self.report.add(name.span(), "pyclass-without-module", message);
        }
        // An exception is pickled as its class and its `args`, which `BaseException` keeps.
        let exception = said.iter().any(|w| w == "extends");
        if !exception && !self.world.pickled.contains(&class) {
            let message =
                format!("{name} cannot be copied or sent to a process pool: __getnewargs__, or a __reduce__ that says why");
            self.report.add(name.span(), "pyclass-without-pickle", message);
        }
        for field in fields.iter().filter(|f| f.words.iter().any(|w| self.world.holds_python(w))) {
            for (method, table) in [("__traverse__", &self.world.traverse), ("__clear__", &self.world.clear)] {
                if !table.get(&class).is_some_and(|used| used.contains(&field.name)) {
                    let message =
                        format!("{class}.{} can hold a Python object, and {method} does not name it", field.name);
                    self.report.add(field.at, "python-field-untraversed", message);
                }
            }
        }
    }

    /// A function that Python calls: R:parse-python-input-at-the-pyo3-boundary, R:a-boundary-crossing-is-not-free.
    fn signature(&mut self, attrs: &[Attribute], sig: &Signature) {
        for arg in &sig.inputs {
            let FnArg::Typed(arg) = arg else { continue };
            let used = words(&arg.ty);
            if let Some(kind) = used.iter().find(|w| UNTYPED.contains(&w.as_str())) {
                let message = format!("`{}` takes a {kind}: name the type, so PyO3 refuses the rest", text(&arg.pat));
                self.report.add(arg.span(), "untyped-argument", message);
            }
            if let [outer, inner] = used.as_slice()
                && outer == "Vec"
                && NUMBERS.contains(&inner.as_str())
            {
                let message =
                    format!("Vec<{inner}> copies the array on each call: PyReadonlyArray of the numpy crate, or &[u8]");
                self.report.add(arg.span(), "copied-buffer", message);
            }
        }
        for attr in attrs.iter().filter(|a| a.path().is_ident("pyo3")) {
            let written = attr.to_token_stream().to_string().replace(' ', "");
            for sentinel in ["=0", "=-1", "=\"\"", "=0.0"] {
                if written.contains(&format!("{sentinel},")) || written.contains(&format!("{sentinel})")) {
                    let message = format!("a default `{sentinel}` stands for absent: Option<T> and None");
                    self.report.add(attr.span(), "sentinel-default", message);
                }
            }
        }
    }

    /// R:test-the-extension-through-python: the half that needs no Python.
    fn exported(&mut self, name: &syn::Ident) {
        if !self.world.exported.contains(&name.to_string()) {
            let message = format!("`{name}` is in no #[pymodule], so Python cannot see it");
            self.report.add(name.span(), "not-exported", message);
        }
    }

    /// `impl From<MyError> for PyErr`: R:a-rust-error-maps-to-a-python-exception-type.
    fn conversion(&mut self, i: &ItemImpl) {
        let mut seen = Exceptions::default();
        seen.visit_item_impl(i);
        for (name, spans) in seen.0 {
            if let Some(again) = spans.get(1) {
                let message = format!("two variants become {name}, so Python cannot tell them apart");
                self.report.add(*again, "variants-share-an-exception", message);
            }
        }
    }

    /// `SomeError::new_err(text)` or `PyErr::new::<SomeError, _>(text)`.
    fn error(&mut self, call: &syn::ExprCall) {
        let Expr::Path(p) = &*call.func else { return };
        let path = words(p);
        let has = |name: &str| path.iter().any(|w| w == name);
        if !(has("new_err") || (has("PyErr") && has("new"))) {
            return;
        }
        let Some(kind) = path.iter().find(|w| GENERIC.contains(&w.as_str())) else { return };
        let given: Vec<String> = call.args.iter().flat_map(words).collect();
        let nameless = matches!(kind.as_str(), "PyRuntimeError" | "PyException" | "PyBaseException");
        if nameless || given.iter().any(|w| matches!(w.as_str(), "to_string" | "format" | "into" | "String")) {
            let message =
                format!("{kind} says it in words only: a named exception, mapped in `impl From<MyError> for PyErr`");
            self.report.add(call.span(), "error-as-text", message);
        }
    }
}

fn text(p: &Pat) -> String {
    p.to_token_stream().to_string()
}

/// Each exception class that is built, and where.
#[derive(Default)]
struct Exceptions(BTreeMap<String, Vec<Span>>);

impl<'ast> Visit<'ast> for Exceptions {
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        let mut parts = p.path.segments.iter().rev();
        if parts.next().is_some_and(|s| s.ident == "new_err")
            && let Some(kind) = parts.next()
        {
            self.0.entry(kind.ident.to_string()).or_default().push(p.span());
        }
        visit::visit_expr_path(self, p);
    }
}

impl<'ast> Visit<'ast> for Walk<'_> {
    fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
        self.class(&s.attrs, &s.ident, &fields(&s.fields));
    }

    fn visit_item_enum(&mut self, e: &'ast syn::ItemEnum) {
        let field = |v: &syn::Variant| Field { name: v.ident.to_string(), at: v.span(), words: owned_words(&v.fields) };
        self.class(&e.attrs, &e.ident, &e.variants.iter().map(field).collect::<Vec<_>>());
    }

    /// R:a-rust-thread-pool-does-not-survive-a-fork.
    fn visit_item_static(&mut self, s: &'ast syn::ItemStatic) {
        if self.world.holds_threads(&words(&s.ty)) {
            let message = format!("{}: after a fork the child has this without its threads: ProcessOwned<T>", s.ident);
            self.report.add(s.ident.span(), "static-thread-pool", message);
        }
        visit::visit_item_static(self, s);
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        let exposed = attribute(&f.attrs, "pyfunction").is_some();
        if exposed {
            self.signature(&f.attrs, &f.sig);
            self.exported(&f.sig.ident);
        }
        let outer = std::mem::replace(&mut self.boundary, exposed);
        visit::visit_item_fn(self, f);
        self.boundary = outer;
    }

    fn visit_item_impl(&mut self, i: &'ast ItemImpl) {
        let methods = attribute(&i.attrs, "pymethods").is_some();
        for item in &i.items {
            if let ImplItem::Fn(f) = item
                && methods
                && !matches!(f.sig.ident.to_string().as_str(), "__exit__" | "__aexit__" | "__traverse__")
            {
                self.signature(&f.attrs, &f.sig);
            }
        }
        let from = |t: &syn::Path| t.segments.last().is_some_and(|s| s.ident == "From");
        if class_of(i) == "PyErr" && i.trait_.as_ref().is_some_and(|(_, t, _)| from(t)) {
            self.conversion(i);
        }
        let outer = std::mem::replace(&mut self.boundary, methods);
        visit::visit_item_impl(self, i);
        self.boundary = outer;
    }

    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let detaches = m.method == "detach" || m.method == "allow_threads";
        let installs = m.method == "install";
        let name = m.method.to_string();
        if (name.starts_with("par_") || name == "into_par_iter") && self.installed == 0 {
            let message = format!("{name} runs in the global pool, whose threads a forked child has not: pool.install");
            self.report.add(m.method.span(), "global-thread-pool", message);
        }
        self.detached += usize::from(detaches);
        self.installed += usize::from(installs);
        visit::visit_expr_method_call(self, m);
        self.detached -= usize::from(detaches);
        self.installed -= usize::from(installs);
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        self.error(c);
        if let Expr::Path(p) = &*c.func
            && let [first, last] = words(p).as_slice()
            && first == "rayon"
            && matches!(last.as_str(), "join" | "scope" | "spawn" | "scope_fifo" | "spawn_fifo")
            && self.installed == 0
        {
            let message = format!("rayon::{last} runs in the global pool, whose threads a forked child has not");
            self.report.add(c.span(), "global-thread-pool", message);
        }
        if let Expr::Path(p) = &*c.func
            && let Some(first) = p.path.segments.first()
            && self.core.iter().any(|k| first.ident == k)
            && self.boundary
            && self.detached == 0
        {
            let name = words(p).join("::");
            let message = format!("`{name}` runs attached, and no other Python thread runs meanwhile: py.detach");
            self.report.add(c.span(), "core-call-while-attached", message);
        }
        visit::visit_expr_call(self, c);
    }

    fn visit_item_macro(&mut self, m: &'ast syn::ItemMacro) {
        if words(m).iter().any(|w| matches!(w.as_str(), "pyclass" | "pymethods" | "pyfunction")) {
            let message = "a macro writes this class or function, so none of these checks can read it".to_owned();
            self.report.add(m.span(), "hidden-in-a-macro", message);
        }
    }
}
