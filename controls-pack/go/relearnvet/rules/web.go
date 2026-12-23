package rules

import (
	"go/ast"
	"go/types"
	"regexp"
	"slices"
	"strings"
)

// RetryBody reports a request or a body from outside a loop that the loop sends more than once.
var RetryBody = newAnalyzer("retrybody", "a-second-try-needs-a-new-body",
	"the first attempt reads the body to its end, so the next one sends nothing", retryBody)

func retryBody(p *pkg) {
	p.functions(func(f function) {
		own(f.body, func(n ast.Node) bool {
			var body *ast.BlockStmt
			switch n := n.(type) {
			case *ast.ForStmt:
				body = n.Body
			case *ast.RangeStmt:
				body = n.Body
			default:
				return true
			}
			outside := func(o types.Object) bool { return o != nil && (o.Pos() < n.Pos() || o.Pos() > n.End()) }
			own(body, func(m ast.Node) bool {
				c, ok := m.(*ast.CallExpr)
				if !ok {
					return true
				}
				if p.calls(c, "net/http.NewRequest", "net/http.NewRequestWithContext", "net/http.Client.Post", "net/http.Post") {
					o := p.obj(c.Args[len(c.Args)-1])
					if outside(o) && method(o.Type(), "Read") != nil && len(p.assigned(body, o)) == 0 && !p.rewound(body, o) {
						p.reportf(c.Pos(), "%s was made before the loop, and the first turn reads it to its end; make it here", o.Name())
					}
				}
				if !p.calls(c, "net/http.Client.Do", "net/http.RoundTripper.RoundTrip", "net/http.Transport.RoundTrip") {
					return true
				}
				req := p.obj(c.Args[0])
				if !outside(req) || len(p.assigned(body, req)) > 0 || p.bodyless(f, req) || p.setsBody(body, req) {
					return true
				}
				p.reportf(c.Pos(), "%s was made before the loop, and the first turn uses up its body; build it here, or take a new body from GetBody", req.Name())
				return true
			})
			return true
		})
	})
}

func (p *pkg) rewound(n ast.Node, o types.Object) (yes bool) {
	ast.Inspect(n, func(n ast.Node) bool {
		if s, ok := n.(*ast.SelectorExpr); ok && p.obj(s.X) == o && (s.Sel.Name == "Seek" || s.Sel.Name == "Reset") {
			yes = true
		}
		return !yes
	})
	return yes
}

// bodyless: the function made the request with a literal nil or http.NoBody.
func (p *pkg) bodyless(f function, req types.Object) (yes bool) {
	ast.Inspect(f.outer(), func(n ast.Node) bool {
		a, ok := n.(*ast.AssignStmt)
		if !ok || len(a.Rhs) != 1 || p.obj(a.Lhs[0]) != req {
			return true
		}
		if c, ok := a.Rhs[0].(*ast.CallExpr); ok && p.calls(c, "net/http.NewRequest", "net/http.NewRequestWithContext") {
			last := c.Args[len(c.Args)-1]
			yes = yes || p.isNil(last) || types.ExprString(last) == "http.NoBody"
		}
		return true
	})
	return yes
}

func (p *pkg) setsBody(n ast.Node, req types.Object) (yes bool) {
	ast.Inspect(n, func(n ast.Node) bool {
		if a, ok := n.(*ast.AssignStmt); ok {
			for _, l := range a.Lhs {
				if s, ok := l.(*ast.SelectorExpr); ok && s.Sel.Name == "Body" && p.obj(s.X) == req {
					yes = true
				}
			}
		}
		return !yes
	})
	return yes
}

const writerTag = "a-wrapped-writer-keeps-its-abilities"

// WriterUnwrap reports a ResponseWriter around another one without Unwrap, and a type assertion that no
// wrapper can satisfy.
var WriterUnwrap = newAnalyzer("writerunwrap", writerTag,
	"a wrapper hides Flush, Hijack and the deadlines unless it has Unwrap and the handler uses http.ResponseController", writerUnwrap)

func writerUnwrap(p *pkg) {
	var writer *types.Interface
	for _, imp := range p.Pkg.Imports() {
		if imp.Path() == "net/http" {
			writer, _ = imp.Scope().Lookup("ResponseWriter").Type().Underlying().(*types.Interface)
		}
	}
	if writer == nil {
		return
	}
	optional := func(t ast.Expr) bool {
		if t == nil {
			return false
		}
		i, ok := p.TypesInfo.TypeOf(t).Underlying().(*types.Interface)
		if !ok {
			return false
		}
		for m := range i.Methods() {
			if slices.Contains([]string{"Flush", "FlushError", "Hijack", "SetReadDeadline", "SetWriteDeadline", "EnableFullDuplex"}, m.Name()) {
				return true
			}
		}
		return false
	}
	isWriter := func(x ast.Expr) bool { return is(p.TypesInfo.TypeOf(x), "net/http", "ResponseWriter") }
	const assertion = "a wrapper with Unwrap does not satisfy this assertion; call http.NewResponseController(w)"
	p.inspect(func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.TypeSpec:
			s, ok := n.Type.(*ast.StructType)
			o := p.TypesInfo.Defs[n.Name]
			if !ok || o == nil || !types.Implements(types.NewPointer(o.Type()), writer) {
				return true
			}
			for _, f := range s.Fields.List {
				if !isWriter(f.Type) {
					continue
				}
				if m := method(o.Type(), "Unwrap"); m == nil || m.Signature().Results().Len() != 1 || !is(m.Signature().Results().At(0).Type(), "net/http", "ResponseWriter") {
					p.reportf(n.Pos(), "%s hides Flush, Hijack and the deadlines of the writer inside; add Unwrap() http.ResponseWriter", n.Name.Name)
				}
			}
		case *ast.TypeAssertExpr:
			if isWriter(n.X) && optional(n.Type) {
				p.reportf(n.Pos(), assertion)
			}
		case *ast.TypeSwitchStmt:
			var x ast.Expr
			ast.Inspect(n.Assign, func(m ast.Node) bool {
				if a, ok := m.(*ast.TypeAssertExpr); ok {
					x = a.X
				}
				return true
			})
			if x == nil || !isWriter(x) {
				return true
			}
			for _, c := range n.Body.List {
				for _, t := range c.(*ast.CaseClause).List {
					if !p.isNil(t) && optional(t) {
						p.reportf(t.Pos(), assertion)
					}
				}
			}
		}
		return true
	})
}

// answers: a call of the function writes an error answer whatever its state is.
type answers struct{}

func (*answers) AFact()         {}
func (*answers) String() string { return "writes an error answer" }

// AnswerReturn reports an error answer that the handler does not leave after.
var AnswerReturn = newAnalyzer("answerreturn", "an-error-answer-ends-the-handler",
	"http.Error writes the answer and does not leave the handler", answerReturn, facts(new(answers)))

func answerReturn(p *pkg) {
	answer := func(s ast.Stmt) *ast.CallExpr {
		e, ok := s.(*ast.ExprStmt)
		if !ok {
			return nil
		}
		c, ok := e.X.(*ast.CallExpr)
		if !ok {
			return nil
		}
		if p.calls(c, "net/http.Error", "net/http.NotFound", "net/http.Redirect") {
			return c
		}
		if f := p.callee(c); f != nil && p.ImportObjectFact(f.Origin(), new(answers)) {
			return c
		}
		if p.givesError(c) {
			return c
		}
		return nil
	}
	for changed := true; changed; {
		changed = false
		for _, file := range p.files {
			for _, d := range file.Decls {
				d, ok := d.(*ast.FuncDecl)
				if !ok || d.Body == nil || d.Type.Results != nil || len(d.Body.List) == 0 || p.isHandler(d) {
					continue
				}
				fn, ok := p.TypesInfo.Defs[d.Name].(*types.Func)
				if !ok || p.ImportObjectFact(fn, new(answers)) {
					continue
				}
				if answer(d.Body.List[len(d.Body.List)-1]) != nil { // the last thing it does
					p.ExportObjectFact(fn, new(answers))
					changed = true
				}
			}
		}
	}
	p.functions(func(f function) {
		lists(f.body, func(list []ast.Stmt) {
			for i, s := range list {
				c := answer(s)
				if c == nil {
					continue
				}
				if next := p.runsNext(s, list[i+1:], f.body); next != nil {
					p.reportf(c.Pos(), "the handler goes on at line %d after this answer; return", p.line(next.Pos()))
				}
			}
		})
	})
}

// givesError: a call without a result that gets the http.ResponseWriter and an error, also through an interface or a
// field, or whose name says error.
func (p *pkg) givesError(c *ast.CallExpr) bool {
	if t, ok := p.TypesInfo.TypeOf(c).(*types.Tuple); !ok || t.Len() != 0 || p.logs(c) {
		return false
	}
	writer, failed := false, strings.Contains(strings.ToLower(lastName(c)), "error")
	for _, a := range c.Args {
		t := p.TypesInfo.TypeOf(a)
		writer = writer || is(t, "net/http", "ResponseWriter")
		failed = failed || !p.isNil(a) && anError(t)
	}
	return writer && failed
}

// isHandler: func(w http.ResponseWriter, r *http.Request), which answers its own client and not for a caller.
func (p *pkg) isHandler(d *ast.FuncDecl) bool {
	t := p.TypesInfo.Defs[d.Name].(*types.Func).Signature().Params()
	return t.Len() == 2 && is(t.At(0).Type(), "net/http", "ResponseWriter") && is(t.At(1).Type(), "net/http", "Request")
}

// runsNext gives the first statement that runs after s, other than logging and leaving, or nil.
func (p *pkg) runsNext(s ast.Stmt, rest []ast.Stmt, body *ast.BlockStmt) ast.Stmt {
	first := func(list []ast.Stmt) (ast.Stmt, bool) {
		for _, s := range list {
			switch s := s.(type) {
			case *ast.ReturnStmt:
				return nil, true
			case *ast.BranchStmt:
				return nil, true // break, continue and goto are not followed
			case *ast.ExprStmt:
				c, ok := s.X.(*ast.CallExpr)
				if ok && p.builtin(c, "panic") {
					return nil, true
				}
				if ok && p.logs(c) {
					continue
				}
				return s, true
			default:
				return s, true
			}
		}
		return nil, false
	}
	if n, done := first(rest); done {
		return n
	}
	for _, n := range p.around(s)[1:] { // then what follows each statement around it
		if _, ok := n.(*ast.FuncLit); ok {
			break
		}
		l := listOf(n)
		for i, m := range l {
			if _, ok := n.(*ast.BlockStmt); ok && isClause(m) {
				break // the next case does not run
			}
			if m != s && m.Pos() <= s.Pos() && s.End() <= m.End() {
				if next, done := first(l[i+1:]); done {
					return next
				}
			}
		}
		if n == body {
			break
		}
	}
	return nil
}

var logName = regexp.MustCompile(`(?i)^(debug|info|warn|warning|error|print|log|trace|fatal)(f|ln|w|context|ctx)?$`)

// logs: a method or a function with the name of a log level, on something that is called a log.
func (p *pkg) logs(c *ast.CallExpr) bool {
	s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr)
	if !ok || !logName.MatchString(s.Sel.Name) || p.calls(c, "net/http.Error") {
		return false
	}
	owner := strings.ToLower(types.ExprString(s.X))
	if n := named(p.TypesInfo.TypeOf(s.X)); n != nil {
		owner += strings.ToLower(n.Obj().Name())
		if n.Obj().Pkg() != nil {
			owner += strings.ToLower(n.Obj().Pkg().Path())
		}
	}
	return strings.Contains(owner, "log") || strings.Contains(owner, "zap")
}

const httpTag = "an-http-call-has-a-timeout-and-closes-its-body"

// HTTPLimits reports an http.Client or an http.Server that waits for ever.
var HTTPLimits = newAnalyzer("httplimits", httpTag,
	"the zero http.Client and http.Server have no timeout", httpLimits)

func httpLimits(p *pkg) {
	want := map[string][]string{"Client": {"Timeout"}, "Server": {"ReadHeaderTimeout", "ReadTimeout"}}
	kind := func(t types.Type) string {
		n, _ := types.Unalias(t).(*types.Named)
		for k := range want {
			if n != nil && is(n, "net/http", k) {
				return k
			}
		}
		return ""
	}
	p.functions(func(f function) {
		if f.decl == nil || f.name == "" {
			return
		}
		p.limits(f.body, kind, want)
	})
	for _, file := range p.files {
		for _, d := range file.Decls {
			if g, ok := d.(*ast.GenDecl); ok {
				p.limits(g, kind, want)
			}
		}
	}
}

func (p *pkg) limits(root ast.Node, kind func(types.Type) string, want map[string][]string) {
	setLater := func(k string) (yes bool) { // c.Timeout = ... in the same function
		ast.Inspect(root, func(n ast.Node) bool {
			if a, ok := n.(*ast.AssignStmt); ok {
				for _, l := range a.Lhs {
					s, ok := l.(*ast.SelectorExpr)
					yes = yes || ok && slices.Contains(want[k], s.Sel.Name) && is(p.TypesInfo.TypeOf(s.X), "net/http", k)
				}
			}
			return !yes
		})
		return yes
	}
	report := func(n ast.Node, k string) {
		if !setLater(k) {
			p.reportf(n.Pos(), "this http.%s has no %s, so one silent peer holds it for ever", k, want[k][0])
		}
	}
	ast.Inspect(root, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.CompositeLit:
			k := kind(p.TypesInfo.TypeOf(n))
			if k == "" {
				return true
			}
			for _, e := range n.Elts {
				kv, ok := e.(*ast.KeyValueExpr)
				if !ok || slices.Contains(want[k], types.ExprString(kv.Key)) {
					return true
				}
			}
			report(n, k)
		case *ast.CallExpr:
			if p.builtin(n, "new") {
				if k := kind(p.TypesInfo.TypeOf(n.Args[0])); k != "" {
					report(n, k)
				}
			}
		case *ast.ValueSpec:
			if n.Type != nil && len(n.Values) == 0 {
				if k := kind(p.TypesInfo.TypeOf(n.Type)); k != "" {
					report(n, k)
				}
			}
		}
		return true
	})
}

// StatusRead reports a response whose body is read and whose status is never looked at.
var StatusRead = newAnalyzer("statusread", httpTag,
	"a 500 comes back with a nil error, so the status is read before the body", statusRead)

func statusRead(p *pkg) {
	p.functions(func(f function) {
		own(f.body, func(n ast.Node) bool {
			a, ok := n.(*ast.AssignStmt)
			if !ok || len(a.Rhs) != 1 || len(a.Lhs) != 2 {
				return true
			}
			resp, ok := p.obj(a.Lhs[0]).(*types.Var)
			if !ok || resp.IsField() || !is(resp.Type(), "net/http", "Response") {
				return true
			}
			status, body, handedOn := false, false, false
			var stack []ast.Node
			ast.Inspect(f.outer(), func(n ast.Node) bool {
				if n == nil {
					stack = stack[:len(stack)-1]
					return true
				}
				if id, ok := n.(*ast.Ident); ok && p.TypesInfo.Uses[id] == resp {
					switch up := stack[len(stack)-1].(type) {
					case *ast.SelectorExpr:
						status = status || strings.HasPrefix(up.Sel.Name, "Status")
						if up.Sel.Name == "Body" && len(stack) > 1 {
							_, method := stack[len(stack)-2].(*ast.SelectorExpr) // resp.Body.Close
							body = body || !method
						}
					case *ast.BinaryExpr, *ast.AssignStmt:
					default:
						handedOn = true
					}
				}
				stack = append(stack, n)
				return true
			})
			if body && !status && !handedOn {
				p.reportf(a.Pos(), "nothing reads %s.StatusCode, so an error page is parsed as data", resp.Name())
			}
			return true
		})
	})
}

func isClause(s ast.Stmt) bool {
	switch s.(type) {
	case *ast.CaseClause, *ast.CommClause:
		return true
	}
	return false
}
