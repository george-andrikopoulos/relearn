package rules

import (
	"go/ast"
	"go/token"
	"go/types"
)

const contextTag = "a-context-is-passed-and-honoured"

// CtxBlock reports a wait that a cancelled context cannot end, in a function that was given a context.
var CtxBlock = newAnalyzer("ctxblock", contextTag,
	"a function with a context waits on a channel, a select or a sleep without watching ctx.Done", ctxBlock)

func ctxBlock(p *pkg) {
	p.functions(func(f function) {
		if !p.hasContext(f) {
			return
		}
		inSelect := map[ast.Node]bool{}
		cancelled := false // a receive after cancel() waits for work that was told to stop
		own(f.body, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.DeferStmt:
				return false
			case *ast.CallExpr:
				if is(p.TypesInfo.TypeOf(n.Fun), "context", "CancelFunc") {
					cancelled = true
				}
				if p.calls(n, "time.Sleep") {
					p.reportf(n.Pos(), "time.Sleep does not end when the context does; select on ctx.Done() and a timer")
				}
			case *ast.SelectStmt:
				ends := false
				for _, c := range n.Body.List {
					c := c.(*ast.CommClause)
					ends = ends || c.Comm == nil || p.stops(c.Comm)
					if c.Comm != nil {
						ast.Inspect(c.Comm, func(m ast.Node) bool { inSelect[m] = true; return true })
					}
				}
				if !ends {
					p.reportf(n.Pos(), "this select has no case for ctx.Done(), so a cancelled caller waits for the other side")
				}
			case *ast.SendStmt:
				if !inSelect[n] && !p.buffered(n.Chan, f) {
					p.reportf(n.Arrow, "a bare send waits for a receiver that may have gone; select on ctx.Done() too")
				}
			case *ast.UnaryExpr:
				if n.Op == token.ARROW && !inSelect[n] && !p.stops(n) && !cancelled {
					p.reportf(n.Pos(), "a bare receive waits for a sender that may have gone; select on ctx.Done() too")
				}
			}
			return true
		})
	})
}

// hasContext: a parameter of the function, or of the declaration around the literal, is a context.
func (p *pkg) hasContext(f function) bool {
	params := f.typ.Params.List
	if f.decl != nil {
		params = append(params[:len(params):len(params)], f.decl.Type.Params.List...)
	}
	for _, field := range params {
		if is(p.TypesInfo.TypeOf(field.Type), "context", "Context") {
			return true
		}
	}
	return false
}

// stops: the statement receives from a Done method, from a timer, or from a channel of empty structs, which is
// a stop signal under another name.
func (p *pkg) stops(n ast.Node) (yes bool) {
	ast.Inspect(n, func(m ast.Node) bool {
		u, ok := m.(*ast.UnaryExpr)
		if !ok || u.Op != token.ARROW {
			return true
		}
		if c, ok := ast.Unparen(u.X).(*ast.CallExpr); ok {
			if s, ok := c.Fun.(*ast.SelectorExpr); ok && s.Sel.Name == "Done" {
				yes = true
			}
		}
		if ch, ok := p.TypesInfo.TypeOf(u.X).Underlying().(*types.Chan); ok {
			s, empty := ch.Elem().Underlying().(*types.Struct)
			yes = yes || empty && s.NumFields() == 0 || is(ch.Elem(), "time", "Time")
		}
		return true
	})
	return yes
}

// buffered: the channel is a local that was made with a capacity.
func (p *pkg) buffered(ch ast.Expr, f function) (yes bool) {
	o := p.obj(ch)
	if o == nil {
		return false
	}
	ast.Inspect(f.outer(), func(n ast.Node) bool {
		if a, ok := n.(*ast.AssignStmt); ok && len(a.Lhs) == len(a.Rhs) {
			for i, l := range a.Lhs {
				c, ok := a.Rhs[i].(*ast.CallExpr)
				yes = yes || ok && p.obj(l) == o && p.builtin(c, "make") && len(c.Args) == 2
			}
		}
		return true
	})
	return yes
}

// CtxDetached reports context.WithoutCancel that no deadline replaces.
var CtxDetached = newAnalyzer("ctxdetached", contextTag,
	"context.WithoutCancel drops the deadline too, so the call that takes it needs a limit of its own", ctxDetached)

func ctxDetached(p *pkg) {
	p.functions(func(f function) {
		var limited []ast.Expr // the first argument of WithTimeout and WithDeadline
		ast.Inspect(f.outer(), func(n ast.Node) bool {
			if c, ok := n.(*ast.CallExpr); ok &&
				p.calls(c, "context.WithTimeout", "context.WithDeadline", "context.WithTimeoutCause", "context.WithDeadlineCause") {
				limited = append(limited, ast.Unparen(c.Args[0]))
			}
			return true
		})
		var target types.Object // of `ctx := context.WithoutCancel(ctx)`
		own(f.body, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.AssignStmt:
				target = nil
				if len(n.Lhs) == 1 {
					target = p.obj(n.Lhs[0])
				}
			case *ast.CallExpr:
				if !p.calls(n, "context.WithoutCancel") {
					return true
				}
				for _, l := range limited {
					if l == n || l.Pos() > n.Pos() && target != nil && p.obj(l) == target {
						return true
					}
				}
				p.reportf(n.Pos(), "context.WithoutCancel also drops the deadline; wrap it in context.WithTimeout")
			}
			return true
		})
	})
}
