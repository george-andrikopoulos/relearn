// Package rules holds one analyzer for each mistake that a Go rule names and that no published linter
// reports. Each Doc begins with the tag of its rule.
package rules

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"

	"golang.org/x/tools/go/analysis"
	"golang.org/x/tools/go/ast/astutil"
	"golang.org/x/tools/go/types/typeutil"
)

// All is every analyzer, in the order of the rules.
func All() []*analysis.Analyzer {
	return []*analysis.Analyzer{
		CtxBlock, CtxDetached, // a-context-is-passed-and-honoured
		LeakOnError,              // a-failed-step-releases-what-came-before
		LoopErr,                  // a-loop-that-ends-is-asked-why
		TypedNil,                 // a-nil-pointer-in-an-interface-is-not-nil
		RecoverDrop, MustDynamic, // a-panic-stays-inside-its-package
		PoolEscape,              // a-pooled-buffer-is-not-yours-after-put
		RetryBody,               // a-second-try-needs-a-new-body
		AppendShared, RangeCopy, // a-slice-shares-its-backing-array
		WriterUnwrap,           // a-wrapped-writer-keeps-its-abilities
		NoLiteral,              // a-zero-value-is-a-state
		ClaimedLen,             // an-announced-length-is-a-claim
		AnswerReturn,           // an-error-answer-ends-the-handler
		HTTPLimits, StatusRead, // an-http-call-has-a-timeout-and-closes-its-body
		LenOverflow, FloatDuration, // an-integer-conversion-wraps-silently
		EnumZero, EnumConv, EnumDecode, // an-iota-constant-is-not-a-closed-set
		JSONTag,               // decoded-json-is-not-validated
		DeferArg,              // defer-runs-when-the-function-returns
		ErrText, LogAndReturn, // every-error-is-checked-and-wrapped
		RawGo,                           // every-goroutine-has-a-way-to-stop
		RawClose,                        // only-the-sender-closes-a-channel
		UnlockPath, Relock, LockedBlock, // shared-state-is-locked-or-owned
		LoopVersion, // the-go-directive-decides-loop-semantics
		TimeUnit,    // a-duration-keeps-its-unit
		StartWait,   // a-started-process-is-waited-for
		TimeKey,     // a-time-is-compared-with-equal
		TrimSet,     // a-trim-takes-a-set-of-characters
		HostJoin,    // an-address-is-joined-by-the-library
		SplitEmpty,  // an-empty-string-splits-into-one-element
		RemotePath,  // filepath-is-for-this-machine-only
	}
}

// pkg is one package without its test files and generated files, and with the allow comments applied.
type pkg struct {
	*analysis.Pass
	files []*ast.File
	allow map[string]map[int]bool // file name, line
}

func newAnalyzer(name, tag, doc string, run func(*pkg), opts ...func(*analysis.Analyzer)) *analysis.Analyzer {
	a := &analysis.Analyzer{Name: name, Doc: tag + ": " + doc}
	a.Run = func(pass *analysis.Pass) (any, error) {
		p := &pkg{Pass: pass, allow: map[string]map[int]bool{}}
		for _, f := range pass.Files {
			file := pass.Fset.Position(f.Package).Filename
			if strings.HasSuffix(file, "_test.go") || ast.IsGenerated(f) {
				continue
			}
			p.files = append(p.files, f)
			p.allow[file] = map[int]bool{}
			for _, g := range f.Comments {
				for _, c := range g.List {
					rest, ok := strings.CutPrefix(c.Text, "//relearn:allow ")
					words := strings.Fields(rest)
					if ok && len(words) >= 2 && words[0] == name {
						line := pass.Fset.Position(c.Pos()).Line
						p.allow[file][line], p.allow[file][line+1] = true, true
					}
				}
			}
		}
		run(p)
		return nil, nil
	}
	for _, o := range opts {
		o(a)
	}
	return a
}

func needs(as ...*analysis.Analyzer) func(*analysis.Analyzer) {
	return func(a *analysis.Analyzer) { a.Requires = as }
}

func facts(fs ...analysis.Fact) func(*analysis.Analyzer) {
	return func(a *analysis.Analyzer) { a.FactTypes = fs }
}

// reportf leaves out test files, generated files and allowed lines: p.allow has a key for every other file.
func (p *pkg) reportf(pos token.Pos, format string, args ...any) {
	if !pos.IsValid() {
		return
	}
	at := p.Fset.PositionFor(pos, false)
	if lines, ok := p.allow[at.Filename]; ok && !lines[at.Line] {
		p.Reportf(pos, format, args...)
	}
}

func (p *pkg) line(pos token.Pos) int { return p.Fset.Position(pos).Line }

func (p *pkg) inspect(f func(ast.Node) bool) {
	for _, file := range p.files {
		ast.Inspect(file, func(n ast.Node) bool { return n != nil && f(n) })
	}
}

// function is a declaration or a literal.
type function struct {
	name string
	typ  *ast.FuncType
	body *ast.BlockStmt
	decl *ast.FuncDecl // the declaration that holds it, nil for a literal in a package variable
}

func (p *pkg) functions(visit func(function)) {
	for _, file := range p.files {
		for _, d := range file.Decls {
			decl, _ := d.(*ast.FuncDecl)
			if decl != nil && decl.Body != nil {
				visit(function{decl.Name.Name, decl.Type, decl.Body, decl})
			}
			ast.Inspect(d, func(n ast.Node) bool {
				if l, ok := n.(*ast.FuncLit); ok {
					visit(function{"", l.Type, l.Body, decl})
				}
				return true
			})
		}
	}
}

// outer is the body of the declaration, or of the literal itself in a package variable.
func (f function) outer() *ast.BlockStmt {
	if f.decl != nil {
		return f.decl.Body
	}
	return f.body
}

// own walks a node without the literals inside it.
func own(n ast.Node, f func(ast.Node) bool) {
	ast.Inspect(n, func(m ast.Node) bool {
		if _, ok := m.(*ast.FuncLit); ok && m != n {
			return false
		}
		return m != nil && f(m)
	})
}

// lists visits every statement list of a body, without the literals inside it.
func lists(body *ast.BlockStmt, f func([]ast.Stmt)) {
	own(body, func(n ast.Node) bool {
		if l := listOf(n); l != nil {
			f(l)
		}
		return true
	})
}

func listOf(n ast.Node) []ast.Stmt {
	switch n := n.(type) {
	case *ast.BlockStmt:
		return n.List
	case *ast.CaseClause:
		return n.Body
	case *ast.CommClause:
		return n.Body
	}
	return nil
}

func (p *pkg) obj(e ast.Expr) types.Object {
	if id, ok := ast.Unparen(e).(*ast.Ident); ok {
		return p.TypesInfo.ObjectOf(id)
	}
	return nil
}

func (p *pkg) callee(c *ast.CallExpr) *types.Func { return typeutil.StaticCallee(p.TypesInfo, c) }

// calls reports whether c calls pkg.name, or pkg.Type.name for a method, also through an interface.
func (p *pkg) calls(c *ast.CallExpr, names ...string) bool {
	f, _ := typeutil.Callee(p.TypesInfo, c).(*types.Func)
	if f == nil || f.Pkg() == nil {
		return false
	}
	full := f.Pkg().Path() + "."
	if r := f.Signature().Recv(); r != nil {
		if n := named(r.Type()); n != nil {
			full += n.Obj().Name() + "."
		}
	}
	return slices.Contains(names, full+f.Name())
}

func (p *pkg) builtin(c *ast.CallExpr, name string) bool {
	id, ok := ast.Unparen(c.Fun).(*ast.Ident)
	if !ok || id.Name != name {
		return false
	}
	_, ok = p.TypesInfo.Uses[id].(*types.Builtin)
	return ok
}

func (p *pkg) constant(e ast.Expr) bool { return p.TypesInfo.Types[e].Value != nil }

func (p *pkg) isNil(e ast.Expr) bool { return p.TypesInfo.Types[ast.Unparen(e)].IsNil() }

func (p *pkg) uses(n ast.Node, o types.Object) (found bool) {
	if o == nil {
		return false
	}
	ast.Inspect(n, func(m ast.Node) bool {
		if id, ok := m.(*ast.Ident); ok && p.TypesInfo.ObjectOf(id) == o {
			found = true
		}
		return !found
	})
	return found
}

// assigned gives the positions where o gets a value inside n.
func (p *pkg) assigned(n ast.Node, o types.Object) (at []token.Pos) {
	ast.Inspect(n, func(m ast.Node) bool {
		switch m := m.(type) {
		case *ast.AssignStmt:
			for _, l := range m.Lhs {
				if p.obj(l) == o {
					at = append(at, m.Pos())
				}
			}
		case *ast.IncDecStmt:
			if p.obj(m.X) == o {
				at = append(at, m.Pos())
			}
		case *ast.UnaryExpr:
			if m.Op == token.AND && p.obj(m.X) == o {
				at = append(at, m.Pos())
			}
		}
		return true
	})
	return at
}

func named(t types.Type) *types.Named {
	if t == nil {
		return nil
	}
	t = types.Unalias(t)
	if ptr, ok := t.(*types.Pointer); ok {
		t = types.Unalias(ptr.Elem())
	}
	n, _ := t.(*types.Named)
	return n
}

// is reports whether t, or what it points to, is path.name.
func is(t types.Type, path, name string) bool {
	n := named(t)
	return n != nil && n.Obj().Pkg() != nil && n.Obj().Pkg().Path() == path && n.Obj().Name() == name
}

var errType = types.Universe.Lookup("error").Type()

func isError(t types.Type) bool { return t != nil && types.Identical(t, errType) }

// anError: an error, or a concrete type that is one.
func anError(t types.Type) bool {
	return t != nil && types.Implements(t, errType.Underlying().(*types.Interface))
}

// method finds an exported method on t or *t.
func method(t types.Type, name string) *types.Func {
	if t == nil {
		return nil
	}
	o, _, _ := types.LookupFieldOrMethod(t, true, nil, name)
	f, _ := o.(*types.Func)
	return f
}

// around gives the nodes around n, innermost first.
func (p *pkg) around(n ast.Node) []ast.Node {
	for _, f := range p.files {
		if f.FileStart <= n.Pos() && n.Pos() < f.FileEnd {
			path, _ := astutil.PathEnclosingInterval(f, n.Pos(), n.End())
			return path
		}
	}
	return nil
}

func (p *pkg) leaves(list []ast.Stmt) bool {
	if len(list) == 0 {
		return false
	}
	switch s := list[len(list)-1].(type) {
	case *ast.ReturnStmt, *ast.BranchStmt:
		return true
	case *ast.ExprStmt:
		c, ok := s.X.(*ast.CallExpr)
		return ok && (p.builtin(c, "panic") || p.calls(c, "os.Exit", "runtime.Goexit", "log.Fatal", "log.Fatalf", "log.Fatalln"))
	}
	return false
}

// fails: the last result is an error and not a literal nil.
func (p *pkg) fails(r *ast.ReturnStmt) bool {
	if len(r.Results) == 0 {
		return false
	}
	last := r.Results[len(r.Results)-1]
	return !p.isNil(last) && anError(p.TypesInfo.TypeOf(last))
}

func hasInfo(t types.Type, i types.BasicInfo) bool {
	if t == nil {
		return false
	}
	b, ok := t.Underlying().(*types.Basic)
	return ok && b.Info()&i != 0
}
