package rules

import (
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

const lockTag = "shared-state-is-locked-or-owned"

// lockCall gives the mutex and the method when n is x.Lock() or one of the other names.
func (p *pkg) lockCall(n ast.Node, names ...string) (x ast.Expr, name string) {
	if s, ok := n.(*ast.ExprStmt); ok {
		n = s.X
	}
	c, ok := n.(*ast.CallExpr)
	if !ok {
		return nil, ""
	}
	sel, ok := c.Fun.(*ast.SelectorExpr)
	if !ok {
		return nil, ""
	}
	for _, m := range names {
		if sel.Sel.Name == m && p.calls(c, "sync.Mutex."+m, "sync.RWMutex."+m, "sync.Locker."+m) {
			return sel.X, m
		}
	}
	return nil, ""
}

func unlockOf(name string) string {
	if name == "RLock" {
		return "RUnlock"
	}
	return "Unlock"
}

func (p *pkg) unlocks(n ast.Node, mutex, unlock string) (yes bool) {
	ast.Inspect(n, func(n ast.Node) bool {
		if c, ok := n.(*ast.CallExpr); ok {
			if x, _ := p.lockCall(c, unlock); x != nil && types.ExprString(x) == mutex {
				yes = true
			}
		}
		return !yes
	})
	return yes
}

// eachLock visits every statement that takes a mutex, with the list it stands in.
func (p *pkg) eachLock(visit func(f function, list []ast.Stmt, i int, x ast.Expr, unlock string)) {
	p.functions(func(f function) {
		lists(f.body, func(list []ast.Stmt) {
			for i, s := range list {
				if x, name := p.lockCall(s, "Lock", "RLock"); x != nil {
					visit(f, list, i, x, unlockOf(name))
				}
			}
		})
	})
}

// UnlockPath reports a return that leaves a mutex locked in a function that unlocks it on another path.
var UnlockPath = newAnalyzer("unlockpath", lockTag,
	"a return between Lock and Unlock leaves the mutex locked for good", unlockPath)

func unlockPath(p *pkg) {
	p.eachLock(func(f function, list []ast.Stmt, i int, x ast.Expr, unlock string) {
		mutex := types.ExprString(x)
		if strings.Contains(strings.ToLower(f.name), "lock") || !p.unlocks(f.body, mutex, unlock) {
			return // the caller unlocks it
		}
		deferred := false
		own(f.body, func(n ast.Node) bool {
			d, ok := n.(*ast.DeferStmt)
			deferred = deferred || ok && p.unlocks(d, mutex, unlock)
			return true
		})
		first := true // a function that unlocks before it locks was called with the lock held, and gives it back so
		own(f.body, func(n ast.Node) bool {
			if c, ok := n.(*ast.CallExpr); ok && c.Pos() < list[i].Pos() {
				if y, name := p.lockCall(c, unlock, "Lock", "RLock"); y != nil && types.ExprString(y) == mutex && first {
					first = false
					deferred = deferred || name == unlock
				}
			}
			return true
		})
		if deferred {
			return
		}
		p.leaks(list[i+1:], func(n ast.Node, _ []ast.Node) bool {
			c, ok := n.(*ast.CallExpr)
			if !ok {
				return false
			}
			y, _ := p.lockCall(c, unlock)
			return y != nil && types.ExprString(y) == mutex
		}, func(r *ast.ReturnStmt) {
			p.reportf(r.Pos(), "%s, locked on line %d, is still locked at this return; write defer %s.%s() on the line after the lock",
				mutex, p.line(list[i].Pos()), mutex, unlock)
		})
	})
}

// held gives the statements that surely run with the mutex held.
func (p *pkg) held(list []ast.Stmt, i int, mutex, unlock string) []ast.Stmt {
	for j := i + 1; j < len(list); j++ {
		if d, ok := list[j].(*ast.DeferStmt); ok && p.unlocks(d, mutex, unlock) {
			for k := j + 1; k < len(list); k++ {
				if p.unlocks(list[k], mutex, unlock) {
					return list[j+1 : k]
				}
			}
			return list[j+1:]
		}
		if p.unlocks(list[j], mutex, unlock) {
			return list[i+1 : j]
		}
	}
	return nil
}

// Relock reports a method that takes a mutex which its caller, a method of the same value, already holds.
var Relock = newAnalyzer("relock", lockTag,
	"a second Lock, or a second RLock with a writer waiting, in one call chain never returns", relock)

func relock(p *pkg) {
	locks := map[*types.Func]map[string]bool{} // the fields of the receiver that a method locks
	bodies := map[*types.Func]*ast.FuncDecl{}
	for _, f := range p.files {
		for _, d := range f.Decls {
			if d, ok := d.(*ast.FuncDecl); ok && d.Recv != nil && d.Body != nil && len(d.Recv.List[0].Names) == 1 {
				if fn, ok := p.TypesInfo.Defs[d.Name].(*types.Func); ok {
					bodies[fn], locks[fn] = d, map[string]bool{}
				}
			}
		}
	}
	for changed := true; changed; {
		changed = false
		for fn, d := range bodies {
			recv := d.Recv.List[0].Names[0].Name
			add := func(field string) {
				if !locks[fn][field] {
					locks[fn][field], changed = true, true
				}
			}
			// Only the statements that run whatever the state is: a lock in a branch may be the one not taken.
			for _, s := range d.Body.List {
				e, ok := s.(*ast.ExprStmt)
				if !ok {
					var values []ast.Expr
					switch s := s.(type) {
					case *ast.ReturnStmt:
						values = s.Results
					case *ast.AssignStmt:
						values = s.Rhs
					}
					for _, v := range values {
						if c, ok := ast.Unparen(v).(*ast.CallExpr); ok && calledOn(c, recv) {
							for field := range locks[p.callee(c)] {
								add(field)
							}
						}
					}
					continue
				}
				if x, _ := p.lockCall(e, "Lock", "RLock"); x != nil {
					if field, ok := strings.CutPrefix(types.ExprString(x), recv+"."); ok {
						add(field)
					}
					continue
				}
				if x, _ := p.lockCall(e, "Unlock", "RUnlock"); x != nil {
					break // called with the lock held, and gives it back first
				}
				if c, ok := e.X.(*ast.CallExpr); ok && calledOn(c, recv) {
					for field := range locks[p.callee(c)] {
						add(field)
					}
				}
			}
		}
	}
	p.eachLock(func(_ function, list []ast.Stmt, i int, x ast.Expr, unlock string) {
		sel, ok := x.(*ast.SelectorExpr)
		if !ok {
			return
		}
		owner, mutex := types.ExprString(sel.X), types.ExprString(x)
		for _, s := range p.held(list, i, mutex, unlock) {
			own(s, func(n ast.Node) bool {
				if _, ok := n.(*ast.GoStmt); ok {
					return false
				}
				if c, ok := n.(*ast.CallExpr); ok && calledOn(c, owner) && locks[p.callee(c)][sel.Sel.Name] {
					p.reportf(c.Pos(), "%s takes %s, which has been held since line %d", types.ExprString(c.Fun), mutex, p.line(list[i].Pos()))
				}
				return true
			})
		}
	})
}

func calledOn(c *ast.CallExpr, recv string) bool {
	s, ok := c.Fun.(*ast.SelectorExpr)
	return ok && types.ExprString(s.X) == recv
}

// LockedBlock reports a wait with a mutex held. Callbacks are not reported: in four projects nearly all were meant.
var LockedBlock = newAnalyzer("lockedblock", lockTag,
	"with a mutex held, a channel operation or a sleep can wait for somebody who needs the mutex", lockedBlock)

func lockedBlock(p *pkg) {
	p.eachLock(func(_ function, list []ast.Stmt, i int, x ast.Expr, unlock string) {
		mutex := types.ExprString(x)
		for _, s := range p.held(list, i, mutex, unlock) {
			p.waits(s, func(at token.Pos, what string) { p.reportf(at, "%s with %s held", what, mutex) })
		}
	})
}

func (p *pkg) waits(n ast.Node, found func(token.Pos, string)) {
	inSelect := map[ast.Node]bool{}
	own(n, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.GoStmt, *ast.DeferStmt:
			return false
		case *ast.SelectStmt:
			polls := false
			for _, c := range n.Body.List {
				comm := c.(*ast.CommClause).Comm
				polls = polls || comm == nil
				if comm != nil {
					ast.Inspect(comm, func(m ast.Node) bool { inSelect[m] = true; return true })
				}
			}
			if !polls {
				found(n.Pos(), "a select that waits")
			}
		case *ast.SendStmt:
			if !inSelect[n] {
				found(n.Pos(), "a channel send")
			}
		case *ast.UnaryExpr:
			if n.Op == token.ARROW && !inSelect[n] {
				found(n.Pos(), "a channel receive")
			}
		case *ast.CallExpr:
			if p.calls(n, "time.Sleep", "sync.WaitGroup.Wait", "net/http.Client.Do", "net/http.Client.Get") {
				found(n.Pos(), types.ExprString(n.Fun))
			}
		}
		return true
	})
}
