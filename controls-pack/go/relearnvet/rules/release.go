package rules

import (
	"go/ast"
	"go/token"
	"go/types"
	"regexp"
)

// LeakOnError reports a return with an error between acquiring a closer and releasing it or handing it on.
var LeakOnError = newAnalyzer("leakonerror", "a-failed-step-releases-what-came-before",
	"a later step fails and the function returns with something open that nobody holds", leakOnError)

func leakOnError(p *pkg) {
	p.functions(func(f function) {
		res := f.typ.Results
		if res == nil || !isError(p.TypesInfo.TypeOf(res.List[len(res.List)-1].Type)) {
			return
		}
		lists(f.body, func(list []ast.Stmt) {
			for i, s := range list {
				a, ok := s.(*ast.AssignStmt)
				if !ok || len(a.Rhs) != 1 || len(a.Lhs) > 2 {
					continue
				}
				c, ok := a.Rhs[0].(*ast.CallExpr)
				if !ok || !p.opens(c) {
					continue
				}
				v, ok := p.obj(a.Lhs[0]).(*types.Var)
				if !ok || v.Name() == "_" || v.IsField() || v.Parent() == p.Pkg.Scope() || !closer(v.Type()) || p.deferred(f, v) {
					continue
				}
				rest := list[i+1:]
				var err types.Object
				if len(a.Lhs) == 2 {
					err = p.obj(a.Lhs[1])
				}
				if len(rest) > 0 && err != nil {
					if chk, ok := rest[0].(*ast.IfStmt); ok && chk.Init == nil && p.uses(chk.Cond, err) {
						if b, ok := chk.Cond.(*ast.BinaryExpr); ok && b.Op == token.EQL {
							continue // if err == nil { return v, nil }: after it nothing is open
						}
						rest = rest[1:] // the step itself failed: nothing was acquired
					}
				}
				p.leaks(rest, func(n ast.Node, parents []ast.Node) bool {
					id, ok := n.(*ast.Ident)
					return ok && p.TypesInfo.ObjectOf(id) == v && p.handsOn(id, parents)
				}, func(r *ast.ReturnStmt) {
					if !p.fails(r) || err != nil && p.sameFailure(r, err, a, f) {
						return
					}
					p.reportf(r.Pos(), "%s, opened on line %d, is still open here and the caller never gets it", v.Name(), p.line(a.Pos()))
				})
			}
		})
	})
}

// sameFailure: the return stands under a test of the error that the acquisition gave, not assigned again since.
func (p *pkg) sameFailure(r *ast.ReturnStmt, err types.Object, acquire *ast.AssignStmt, f function) bool {
	for _, n := range p.around(r) {
		i, ok := n.(*ast.IfStmt)
		if !ok || !p.uses(i.Cond, err) {
			continue
		}
		for _, at := range p.assigned(f.body, err) {
			if at > acquire.Pos() && at < i.Body.Pos() {
				return false
			}
		}
		return true
	}
	return false
}

func closer(t types.Type) bool {
	if is(t, "net/http", "Response") || is(t, "database/sql", "Rows") || is(t, "database/sql", "Stmt") {
		return false // bodyclose and sqlclosecheck know these better
	}
	if n := named(t); n != nil && n.Obj().Pkg() != nil && memoryOnly.MatchString(n.Obj().Pkg().Path()) {
		return false // its Close ends a format and gives nothing back
	}
	m := method(t, "Close")
	if m == nil {
		return false
	}
	s := m.Signature()
	return s.Params().Len() == 0 && (s.Results().Len() == 0 || s.Results().Len() == 1 && isError(s.Results().At(0).Type()))
}

var (
	memoryOnly  = regexp.MustCompile(`^(archive|compress|mime|encoding|bufio|crypto)(/|$)|/(zstd|lz4|snappy|brotli)$`)
	openName    = regexp.MustCompile(`(?i)^(open|create|dial|listen|accept|new|connect|start|acquire|mktemp)`)
	releaseName = regexp.MustCompile(`(?i)(close|release|stop|shutdown|abort|cancel|kill|cleanup|destroy|disconnect|terminate|remove)`)
	keepName    = regexp.MustCompile(`(?i)^(add|register|set|put|push|store|track|append|manage|clean|own|with|use)`)
)

func calledName(c *ast.CallExpr) string {
	switch f := ast.Unparen(c.Fun).(type) {
	case *ast.Ident:
		return f.Name
	case *ast.SelectorExpr:
		return f.Sel.Name
	}
	return ""
}

// opens: a getter returns something that another place owns, so only names that make a thing count.
func (p *pkg) opens(c *ast.CallExpr) bool {
	return !p.TypesInfo.Types[c.Fun].IsType() && openName.MatchString(calledName(c))
}

// deferred: some defer or some literal of the function mentions v.
func (p *pkg) deferred(f function, v types.Object) (yes bool) {
	ast.Inspect(f.body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.DeferStmt:
			yes = yes || p.uses(n, v)
		case *ast.FuncLit:
			yes = yes || p.uses(n, v)
		}
		return !yes
	})
	return yes
}

// handsOn: this mention of the thing releases it, or gives it to something else that may release it.
func (p *pkg) handsOn(id *ast.Ident, parents []ast.Node) bool {
	if len(parents) == 0 {
		return true
	}
	switch up := parents[len(parents)-1].(type) {
	case *ast.SelectorExpr:
		return releaseName.MatchString(up.Sel.Name)
	case *ast.BinaryExpr:
		return false
	case *ast.CallExpr:
		// A step that takes the thing and gives back only numbers and an error did not take it over.
		if name := calledName(up); keepName.MatchString(name) || releaseName.MatchString(name) {
			return true
		}
		switch t := p.TypesInfo.TypeOf(up).(type) {
		case *types.Tuple:
			for v := range t.Variables() {
				if _, basic := v.Type().Underlying().(*types.Basic); !basic && !isError(v.Type()) {
					return true
				}
			}
			return t.Len() == 0
		default:
			return !isError(t)
		}
	}
	return true
}

// leaks calls wrong for each return that no release covers. A release counts for the returns after it, unless
// it stands in a branch that leaves by itself, because the other paths never ran it.
func (p *pkg) leaks(rest []ast.Stmt, releases func(n ast.Node, parents []ast.Node) bool, wrong func(*ast.ReturnStmt)) {
	type release struct{ pos, from, to token.Pos } // covers only [from, to) where these are set
	var done []release
	var returns []*ast.ReturnStmt
	for _, s := range rest {
		var stack []ast.Node
		inLit := func() bool {
			for _, n := range stack {
				if _, ok := n.(*ast.FuncLit); ok {
					return true
				}
			}
			return false
		}
		ast.Inspect(s, func(n ast.Node) bool {
			if n == nil {
				stack = stack[:len(stack)-1]
				return true
			}
			if r, ok := n.(*ast.ReturnStmt); ok && !inLit() {
				returns = append(returns, r)
			}
			if releases(n, stack) {
				m := release{pos: n.Pos()}
				if !inLit() {
					for i := len(stack) - 1; i >= 0; i-- {
						if l := listOf(stack[i]); p.leaves(l) {
							m.from, m.to = stack[i].Pos(), stack[i].End()
							break
						}
					}
				}
				done = append(done, m)
			}
			stack = append(stack, n)
			return true
		})
	}
	for _, r := range returns {
		held := true
		for _, m := range done {
			if m.pos < r.End() && (!m.from.IsValid() || m.from <= r.Pos() && r.Pos() < m.to) {
				held = false
			}
		}
		if held {
			wrong(r)
		}
	}
}
