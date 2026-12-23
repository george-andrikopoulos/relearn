package rules

import (
	"go/ast"
	"go/build/constraint"
	"go/parser"
	"go/token"
	"go/types"
	"go/version"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

const zeroTag = "a-zero-value-is-a-state"

// constructor names the function that is the only way to a valid value.
type constructor struct{ Name string }

func (*constructor) AFact()           {}
func (c *constructor) String() string { return "made by " + c.Name }

// NoLiteral reports T{} and new(T) outside the package, for a type whose fields are all private and whose
// constructor can refuse.
var NoLiteral = newAnalyzer("noliteral", zeroTag,
	"T{} skips the constructor that checks the value", noLiteral, facts(new(constructor)))

func noLiteral(p *pkg) {
	scope := p.Pkg.Scope()
	for _, name := range scope.Names() {
		f, ok := scope.Lookup(name).(*types.Func)
		if !ok || !f.Exported() || !strings.HasPrefix(name, "New") && !strings.HasPrefix(name, "Parse") {
			continue
		}
		res := f.Signature().Results()
		if res.Len() != 2 || !isError(res.At(1).Type()) {
			continue
		}
		n := named(res.At(0).Type())
		if n == nil || n.Obj().Pkg() != p.Pkg || !n.Obj().Exported() || p.ImportObjectFact(n.Obj(), new(constructor)) {
			continue
		}
		s, ok := n.Underlying().(*types.Struct)
		if !ok || s.NumFields() == 0 || method(n, "IsZero") != nil {
			continue // with IsZero, as in time.Time, the zero value is a state that callers can ask for
		}
		private := true
		for v := range s.Fields() {
			private = private && !v.Exported()
		}
		if private {
			p.ExportObjectFact(n.Obj(), &constructor{f.Pkg().Name() + "." + name})
		}
	}
	made := func(e ast.Expr) (string, bool) {
		n, ok := types.Unalias(p.TypesInfo.TypeOf(e)).(*types.Named)
		var c constructor
		if !ok || n.Obj().Pkg() == nil || n.Obj().Pkg() == p.Pkg || !p.ImportObjectFact(n.Obj(), &c) {
			return "", false
		}
		return c.Name, true
	}
	failing := map[ast.Node]bool{} // return T{}, err
	p.inspect(func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.ReturnStmt:
			if p.fails(n) {
				for _, r := range n.Results {
					failing[ast.Unparen(r)] = true
				}
			}
		case *ast.CompositeLit:
			if c, ok := made(n); ok && !failing[n] {
				p.reportf(n.Pos(), "%s was never checked; call %s", types.ExprString(n), c)
			}
		case *ast.CallExpr:
			if p.builtin(n, "new") {
				if c, ok := made(n.Args[0]); ok {
					p.reportf(n.Pos(), "%s was never checked; call %s", types.ExprString(n), c)
				}
			}
		}
		return true
	})
}

// JSONTag reports an option in the place of the name, and an option that does not exist.
var JSONTag = newAnalyzer("jsontag", "decoded-json-is-not-validated",
	"`json:\"omitempty\"` names the field omitempty", jsonTag)

func jsonTag(p *pkg) {
	options := []string{"omitempty", "omitzero", "string", "inline", "unknown", "embed", "case:ignore", "case:strict"}
	p.inspect(func(n ast.Node) bool {
		f, ok := n.(*ast.Field)
		if !ok || f.Tag == nil {
			return true
		}
		raw, err := strconv.Unquote(f.Tag.Value)
		if err != nil {
			return true
		}
		tag, ok := reflect.StructTag(raw).Lookup("json")
		if !ok {
			return true
		}
		parts := strings.Split(tag, ",")
		if slices.Contains([]string{"omitempty", "omitzero"}, parts[0]) {
			p.reportf(f.Tag.Pos(), "this names the field %q; the option needs a comma before it", parts[0])
		}
		for _, o := range parts[1:] {
			if o != "" && !slices.Contains(options, o) && !strings.HasPrefix(o, "format:") {
				p.reportf(f.Tag.Pos(), "encoding/json has no option %q, and ignores it", o)
			}
		}
		return true
	})
}

// DeferArg reports a deferred call with an argument that changes before the call runs.
var DeferArg = newAnalyzer("deferarg", "defer-runs-when-the-function-returns",
	"the arguments of a deferred call are read at the defer, not when it runs", deferArg)

func deferArg(p *pkg) {
	p.functions(func(f function) {
		own(f.body, func(n ast.Node) bool {
			d, ok := n.(*ast.DeferStmt)
			if !ok {
				return true
			}
			if _, ok := d.Call.Fun.(*ast.FuncLit); ok {
				return true // the author gave the literal the value of now on purpose
			}
			for _, a := range d.Call.Args {
				if s, ok := ast.Unparen(a).(*ast.SelectorExpr); ok { // s.count
					text := types.ExprString(s)
					if v, ok := p.TypesInfo.Uses[s.Sel].(*types.Var); !ok || !v.IsField() || shares(v.Type()) {
						continue
					}
					own(f.body, func(n ast.Node) bool {
						var l []ast.Expr
						switch n := n.(type) {
						case *ast.AssignStmt:
							l = n.Lhs
						case *ast.IncDecStmt:
							l = []ast.Expr{n.X}
						}
						for _, l := range l {
							if l.Pos() > d.End() && types.ExprString(l) == text {
								p.reportf(a.Pos(), "%s is read now, and line %d changes it before this call runs; defer a function literal", text, p.line(l.Pos()))
								return false
							}
						}
						return true
					})
				}
				v, ok := p.obj(a).(*types.Var)
				if !ok || shares(v.Type()) {
					continue
				}
				for _, at := range p.assigned(f.body, v) {
					if at > d.End() {
						p.reportf(a.Pos(), "%s is read now, and line %d changes it before this call runs; defer a function literal", v.Name(), p.line(at))
						break
					}
				}
			}
			return true
		})
	})
}

// shares: the value copied at the defer still leads to the same thing.
func shares(t types.Type) bool {
	switch t.Underlying().(type) {
	case *types.Pointer, *types.Chan, *types.Map, *types.Signature, *types.Slice:
		return true
	case *types.Interface:
		return !isError(t)
	}
	return false
}

const errorTag = "every-error-is-checked-and-wrapped"

// ErrText reports a decision that reads the message of an error, and a wrapping that adds no context.
var ErrText = newAnalyzer("errtext", errorTag,
	"a message is for people and changes without notice, so nothing branches on it", errText)

func errText(p *pkg) {
	message := func(e ast.Expr) (found bool) {
		ast.Inspect(e, func(n ast.Node) bool {
			if c, ok := n.(*ast.CallExpr); ok {
				if s, ok := c.Fun.(*ast.SelectorExpr); ok && s.Sel.Name == "Error" && len(c.Args) == 0 && anError(p.TypesInfo.TypeOf(s.X)) {
					found = true
				}
			}
			return !found
		})
		return found
	}
	const msg = "this branches on the text of an error; match a value with errors.Is or a type with errors.As"
	p.inspect(func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.BinaryExpr:
			if (n.Op == token.EQL || n.Op == token.NEQ) && (message(n.X) || message(n.Y)) && hasInfo(p.TypesInfo.TypeOf(n.X), types.IsString) {
				p.reportf(n.Pos(), msg)
				return false
			}
		case *ast.SwitchStmt:
			if n.Tag != nil && message(n.Tag) {
				p.reportf(n.Tag.Pos(), msg)
			}
		case *ast.CallExpr:
			if p.calls(n, "strings.Contains", "strings.HasPrefix", "strings.HasSuffix", "strings.EqualFold", "strings.Index",
				"strings.ContainsAny", "regexp.MatchString", "regexp.Regexp.MatchString", "regexp.Regexp.FindStringSubmatch") {
				for _, a := range n.Args {
					if message(a) {
						p.reportf(n.Pos(), msg)
						return false
					}
				}
			}
			if p.calls(n, "fmt.Errorf") && len(n.Args) == 2 {
				if v := p.TypesInfo.Types[n.Args[0]].Value; v != nil && v.ExactString() == `"%w"` {
					p.reportf(n.Pos(), `"%%w" alone adds nothing; say what this layer was doing`)
				}
			}
		}
		return true
	})
}

// LogAndReturn reports an error that is both logged and handed to the caller.
var LogAndReturn = newAnalyzer("logandreturn", errorTag,
	"an error that is logged and then returned is reported once for each layer", logAndReturn)

func logAndReturn(p *pkg) {
	p.functions(func(f function) {
		lists(f.body, func(list []ast.Stmt) {
			for i, s := range list {
				e, ok := s.(*ast.ExprStmt)
				if !ok {
					continue
				}
				c, ok := e.X.(*ast.CallExpr)
				if !ok || !p.logs(c) && !p.logs(chain(c)) || strings.HasPrefix(lastName(c), "Debug") || strings.HasPrefix(lastName(chain(c)), "Debug") {
					continue
				}
				var err types.Object
				ast.Inspect(c, func(n ast.Node) bool {
					if id, ok := n.(*ast.Ident); ok && isError(p.TypesInfo.TypeOf(id)) {
						err = p.TypesInfo.Uses[id]
					}
					return true
				})
				if err == nil {
					continue
				}
				if r, ok := list[len(list)-1].(*ast.ReturnStmt); ok && i < len(list)-1 && len(p.assigned(&ast.BlockStmt{List: list[i+1:]}, err)) == 0 {
					for _, x := range r.Results {
						if p.uses(x, err) {
							p.reportf(c.Pos(), "%s is logged here and returned on line %d; do one of the two", err.Name(), p.line(r.Pos()))
							break
						}
					}
				}
			}
		})
	})
}

// chain gives the first call of log.Error().Err(err).Msg("...").
func chain(c *ast.CallExpr) *ast.CallExpr {
	for {
		s, ok := c.Fun.(*ast.SelectorExpr)
		if !ok {
			return c
		}
		in, ok := s.X.(*ast.CallExpr)
		if !ok {
			return c
		}
		c = in
	}
}

var heldPackage = regexp.MustCompile(`(^|/)held(test)?$`)

// RawGo reports a go statement outside the package that owns goroutines.
var RawGo = newAnalyzer("rawgo", "every-goroutine-has-a-way-to-stop",
	"go f() gives no way to wait, to stop or to hear an error; start it in a held.Scope", func(p *pkg) {
		if heldPackage.MatchString(p.Pkg.Path()) {
			return
		}
		p.inspect(func(n ast.Node) bool {
			if g, ok := n.(*ast.GoStmt); ok {
				p.reportf(g.Pos(), "nothing waits for this goroutine, stops it or recovers its panic; use held.Run and Scope.Go")
			}
			return true
		})
	})

// RawClose reports close outside the package that owns channels.
var RawClose = newAnalyzer("rawclose", "only-the-sender-closes-a-channel",
	"a second close and a send after a close panic, so one place closes", func(p *pkg) {
		if heldPackage.MatchString(p.Pkg.Path()) {
			return
		}
		p.inspect(func(n ast.Node) bool {
			if c, ok := n.(*ast.CallExpr); ok && p.builtin(c, "close") {
				p.reportf(c.Pos(), "a second close panics, and so does a send after it; use held.Produce for data and held.Signal for a stop")
			}
			return true
		})
	})

// LoopVersion reports a file that still has one loop variable for all iterations.
var LoopVersion = newAnalyzer("loopversion", "the-go-directive-decides-loop-semantics",
	"below go 1.22 every closure of a loop sees the last value", func(p *pkg) {
		for _, f := range p.Files { // tests and generated files too
			v := p.TypesInfo.FileVersions[f]
			if v == "" || version.Compare(v, "go1.22") >= 0 {
				continue
			}
			p.Reportf(f.Name.Pos(), "this file is %s, where a loop has one variable for all its iterations; raise the go directive, or the //go:build line, to 1.22", v)
		}
		for _, name := range p.IgnoredFiles { // another system or build tag compiles these
			b, err := p.ReadFile(name)
			if err != nil {
				continue
			}
			f, err := parser.ParseFile(p.Fset, name, b, parser.ParseComments|parser.PackageClauseOnly)
			if err != nil {
				continue
			}
			for _, g := range f.Comments {
				for _, c := range g.List {
					e, err := constraint.Parse(c.Text)
					if err != nil || c.Pos() > f.Package {
						continue
					}
					if v := constraint.GoVersion(e); v != "" && version.Compare(v, "go1.22") < 0 {
						p.Reportf(f.Name.Pos(), "this file may be compiled as %s, where a loop has one variable for all its iterations; raise its //go:build line to 1.22", v)
					}
				}
			}
		}
	})
