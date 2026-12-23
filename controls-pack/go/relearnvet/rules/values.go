package rules

import (
	"go/ast"
	"go/token"
	"go/types"
	"regexp"

	"golang.org/x/tools/go/analysis/passes/buildssa"
	"golang.org/x/tools/go/ssa"
)

// LoopErr reports a loop over a scanner, over rows or over any iterator with an Err method, when nothing after
// the loop asks for the error. The scannererr analyzer of x/tools accepts a call of Err anywhere, also in the loop.
var LoopErr = newAnalyzer("looperr", "a-loop-that-ends-is-asked-why",
	"Scan and Next return false at the end and after a failure, and only Err after the loop tells which", loopErr)

func loopErr(p *pkg) {
	p.functions(func(f function) {
		seen := map[token.Pos]bool{}
		var stack []ast.Node
		ast.Inspect(f.body, func(n ast.Node) bool {
			if n == nil {
				stack = stack[:len(stack)-1]
				return true
			}
			if _, ok := n.(*ast.FuncLit); ok {
				return false // visited by itself
			}
			stack = append(stack, n)
			c, ok := n.(*ast.CallExpr)
			if !ok {
				return true
			}
			s, ok := c.Fun.(*ast.SelectorExpr)
			if !ok || s.Sel.Name != "Scan" && s.Sel.Name != "Next" || !hasInfo(p.TypesInfo.TypeOf(c), types.IsBoolean) || !hasErr(p.TypesInfo.TypeOf(s.X)) {
				return true
			}
			from, to := c.Pos(), c.End() // the outermost loop that turns this same value
			for _, up := range stack {
				switch up.(type) {
				case *ast.ForStmt, *ast.RangeStmt:
					if o := p.root(s.X); o == nil || o.Pos() < up.Pos() {
						from, to = up.Pos(), up.End()
					}
				default:
					continue
				}
				if from != c.Pos() {
					break
				}
			}
			if name := types.ExprString(s.X); !seen[from] && !asksAfter(f.outer(), name, from, to) {
				seen[from] = true
				p.reportf(from, "nothing after this loop calls %s.Err(), so a failure looks like the end of the data", name)
			}
			return true
		})
	})
}

// asksAfter: x.Err() is called after the loop, or in a defer from before it.
func asksAfter(body ast.Node, name string, from, to token.Pos) (yes bool) {
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.DeferStmt:
			yes = yes || n.Pos() < from && callsErr(n, name)
		case *ast.CallExpr:
			yes = yes || n.Pos() >= to && callsErr(n, name)
		}
		return !yes
	})
	return yes
}

// root is the variable at the left of x.y.z.
func (p *pkg) root(e ast.Expr) types.Object {
	for {
		s, ok := ast.Unparen(e).(*ast.SelectorExpr)
		if !ok {
			return p.obj(e)
		}
		e = s.X
	}
}

func callsErr(n ast.Node, name string) (yes bool) {
	ast.Inspect(n, func(n ast.Node) bool {
		if s, ok := n.(*ast.SelectorExpr); ok && s.Sel.Name == "Err" && types.ExprString(s.X) == name {
			yes = true
		}
		return !yes
	})
	return yes
}

func hasErr(t types.Type) bool {
	m := method(t, "Err")
	if m == nil {
		return false
	}
	s := m.Signature()
	return s.Params().Len() == 0 && s.Results().Len() == 1 && isError(s.Results().At(0).Type())
}

// nilResult: the only pointer result of the function is nil on some path, and no error result says so.
type nilResult struct{}

func (*nilResult) AFact()         {}
func (*nilResult) String() string { return "may return a nil pointer" }

// TypedNil reports a pointer that can be nil and that becomes an interface with methods without a test.
var TypedNil = newAnalyzer("typednil", "a-nil-pointer-in-an-interface-is-not-nil",
	"a nil pointer put into an interface is not equal to nil", typedNil, needs(buildssa.Analyzer), facts(new(nilResult)))

func typedNil(p *pkg) {
	prog := p.ResultOf[buildssa.Analyzer].(*buildssa.SSA)
	var mayNil func(v ssa.Value, seen map[ssa.Value]bool) bool
	mayNil = func(v ssa.Value, seen map[ssa.Value]bool) bool {
		if seen[v] {
			return false
		}
		seen[v] = true
		switch v := v.(type) {
		case *ssa.Const:
			return v.IsNil()
		case *ssa.Phi:
			for i, e := range v.Edges {
				if mayNil(e, seen) && !testedAt(e, v.Block().Preds[i]) {
					return true
				}
			}
		case *ssa.ChangeType:
			return mayNil(v.X, seen)
		case *ssa.Call:
			if f := v.Call.StaticCallee(); f != nil {
				if o, ok := f.Object().(*types.Func); ok && o != nil {
					return p.ImportObjectFact(o, new(nilResult))
				}
			}
		}
		return false
	}
	for changed := true; changed; {
		changed = false
		for _, f := range prog.SrcFuncs {
			o, ok := f.Object().(*types.Func)
			if !ok || f.Signature.Results().Len() != 1 || !pointer(f.Signature.Results().At(0).Type()) || p.ImportObjectFact(o, new(nilResult)) {
				continue
			}
			for _, b := range f.Blocks {
				if r, ok := b.Instrs[len(b.Instrs)-1].(*ssa.Return); ok && mayNil(r.Results[0], map[ssa.Value]bool{}) {
					p.ExportObjectFact(o, new(nilResult))
					changed = true
					break
				}
			}
		}
	}
	for _, f := range prog.SrcFuncs {
		for _, b := range f.Blocks {
			for _, i := range b.Instrs {
				m, ok := i.(*ssa.MakeInterface)
				if !ok || !pointer(m.X.Type()) || m.Type().Underlying().(*types.Interface).NumMethods() == 0 {
					continue
				}
				if !mayNil(m.X, map[ssa.Value]bool{}) || testedAt(m.X, b) {
					continue
				}
				pos := m.Pos()
				for _, r := range *m.Referrers() {
					if !pos.IsValid() {
						pos = r.Pos()
					}
				}
				p.reportf(pos, "this %s can be a nil pointer, and inside %s it is not equal to nil; return or pass a literal nil",
					types.TypeString(m.X.Type(), types.RelativeTo(p.Pkg)), types.TypeString(m.Type(), types.RelativeTo(p.Pkg)))
			}
		}
	}
}

func pointer(t types.Type) bool {
	_, ok := t.Underlying().(*types.Pointer)
	return ok
}

// testedAt: b runs only after `v != nil` was true.
func testedAt(v ssa.Value, b *ssa.BasicBlock) bool {
	for ; b != nil && b.Idom() != nil; b = b.Idom() {
		d := b.Idom()
		i, ok := d.Instrs[len(d.Instrs)-1].(*ssa.If)
		if !ok || len(b.Preds) != 1 {
			continue
		}
		c, ok := i.Cond.(*ssa.BinOp)
		if !ok {
			continue
		}
		x, y := c.X, c.Y
		if k, ok := x.(*ssa.Const); ok && k.IsNil() {
			x, y = y, x
		}
		if k, ok := y.(*ssa.Const); !ok || !k.IsNil() || x != v {
			continue
		}
		if c.Op == token.NEQ && d.Succs[0] == b || c.Op == token.EQL && d.Succs[1] == b {
			return true
		}
	}
	return false
}

const panicTag = "a-panic-stays-inside-its-package"

// RecoverDrop reports a recover whose value goes nowhere.
var RecoverDrop = newAnalyzer("recoverdrop", panicTag,
	"a recover that throws the value away hides the failure and goes on with whatever state the panic left", recoverDrop)

func recoverDrop(p *pkg) {
	const msg = "the value of this recover is lost; turn it into an error with debug.Stack(), or panic again"
	p.inspect(func(n ast.Node) bool {
		isRecover := func(e ast.Expr) bool {
			c, ok := ast.Unparen(e).(*ast.CallExpr)
			return ok && p.builtin(c, "recover")
		}
		switch n := n.(type) {
		case *ast.ExprStmt:
			if isRecover(n.X) {
				p.reportf(n.Pos(), msg)
			}
		case *ast.DeferStmt:
			if p.builtin(n.Call, "recover") {
				p.reportf(n.Pos(), "a deferred recover() stops nothing: it must be called inside a deferred function")
			}
		case *ast.BinaryExpr:
			if isRecover(n.X) || isRecover(n.Y) {
				p.reportf(n.Pos(), msg)
			}
		case *ast.AssignStmt:
			if len(n.Rhs) == 1 && isRecover(n.Rhs[0]) {
				v := p.obj(n.Lhs[0])
				if v == nil {
					if id, ok := n.Lhs[0].(*ast.Ident); ok && id.Name == "_" {
						p.reportf(n.Pos(), msg)
					}
					return true
				}
				used := false // other than in a comparison with nil
				for _, f := range p.files {
					if f.FileStart > n.Pos() || n.Pos() >= f.FileEnd {
						continue
					}
					ast.Inspect(f, func(m ast.Node) bool {
						if b, ok := m.(*ast.BinaryExpr); ok && (p.isNil(b.Y) && p.obj(b.X) == v || p.isNil(b.X) && p.obj(b.Y) == v) {
							return false
						}
						if id, ok := m.(*ast.Ident); ok && p.TypesInfo.Uses[id] == v && id.Pos() > n.End() {
							used = true
						}
						return !used
					})
				}
				if !used {
					p.reportf(n.Pos(), msg)
				}
			}
		}
		return true
	})
}

var mustName = regexp.MustCompile(`^Must[A-Z]`)

// MustDynamic reports a MustX call on text that is not a constant.
var MustDynamic = newAnalyzer("mustdynamic", panicTag,
	"a MustX function panics on bad input, so its text is a constant known at initialisation", mustDynamic)

func mustDynamic(p *pkg) {
	for _, file := range p.files {
		for _, d := range file.Decls {
			fn, ok := d.(*ast.FuncDecl)
			if !ok || fn.Body == nil || fn.Name.Name == "init" || fn.Name.Name == "main" || mustName.MatchString(fn.Name.Name) {
				continue
			}
			ast.Inspect(fn.Body, func(n ast.Node) bool {
				c, ok := n.(*ast.CallExpr)
				if !ok || !mustName.MatchString(calledName(c)) {
					return true
				}
				for _, a := range c.Args {
					if hasInfo(p.TypesInfo.TypeOf(a), types.IsString) && !p.constant(a) {
						p.reportf(c.Pos(), "%s panics when %s is malformed, and it is only known at run time", types.ExprString(c.Fun), types.ExprString(a))
						return true
					}
				}
				return true
			})
		}
	}
}

// PoolEscape reports memory of a sync.Pool that is still used after Put.
var PoolEscape = newAnalyzer("poolescape", "a-pooled-buffer-is-not-yours-after-put",
	"after Put the memory belongs to the next Get, so nothing may return, store or read it", poolEscape)

func poolEscape(p *pkg) {
	p.functions(func(f function) {
		lists(f.body, func(list []ast.Stmt) {
			for i, s := range list {
				var c *ast.CallExpr
				deferred := false
				switch s := s.(type) {
				case *ast.ExprStmt:
					c, _ = s.X.(*ast.CallExpr)
				case *ast.DeferStmt:
					deferred, c = true, s.Call
					if l, ok := s.Call.Fun.(*ast.FuncLit); ok {
						c = nil
						ast.Inspect(l, func(n ast.Node) bool {
							if in, ok := n.(*ast.CallExpr); ok && p.calls(in, "sync.Pool.Put") {
								c = in
							}
							return true
						})
					}
				}
				if c == nil || !p.calls(c, "sync.Pool.Put") {
					continue
				}
				v := p.obj(c.Args[0])
				if v == nil {
					continue
				}
				shared := map[types.Object]bool{v: true}
				own(f.body, func(n ast.Node) bool { // b := buf.Bytes()
					if a, ok := n.(*ast.AssignStmt); ok && len(a.Lhs) == len(a.Rhs) {
						for i, r := range a.Rhs {
							if o := p.obj(a.Lhs[i]); o != nil && p.aliases(r, shared) {
								shared[o] = true
							}
						}
					}
					return true
				})
				if deferred {
					own(f.body, func(n ast.Node) bool {
						switch n := n.(type) {
						case *ast.ReturnStmt:
							for _, r := range n.Results {
								if p.aliases(r, shared) {
									p.reportf(r.Pos(), "%s is memory of the pool, and the deferred Put has given it back when the caller reads it; return a copy", types.ExprString(r))
								}
							}
						case *ast.AssignStmt:
							for i, l := range n.Lhs {
								switch ast.Unparen(l).(type) {
								case *ast.SelectorExpr, *ast.IndexExpr:
									if len(n.Lhs) == len(n.Rhs) && p.aliases(n.Rhs[i], shared) && !p.aliasRoot(l, shared) {
										p.reportf(n.Pos(), "%s is memory of the pool; store a copy", types.ExprString(n.Rhs[i]))
									}
								}
							}
						case *ast.SendStmt:
							if p.aliases(n.Value, shared) {
								p.reportf(n.Pos(), "%s is memory of the pool; send a copy", types.ExprString(n.Value))
							}
						}
						return true
					})
					continue
				}
				for _, later := range list[i+1:] {
					if a, ok := later.(*ast.AssignStmt); ok && p.obj(a.Lhs[0]) == v {
						break
					}
					hit := false
					ast.Inspect(later, func(n ast.Node) bool {
						if id, ok := n.(*ast.Ident); ok && !hit && shared[p.TypesInfo.Uses[id]] {
							hit = true
							p.reportf(id.Pos(), "%s was given back to the pool on line %d", id.Name, p.line(c.Pos()))
						}
						return !hit
					})
					if hit {
						break
					}
				}
			}
		})
	})
}

func (p *pkg) aliasRoot(e ast.Expr, shared map[types.Object]bool) bool {
	for {
		switch x := ast.Unparen(e).(type) {
		case *ast.SelectorExpr:
			e = x.X
		case *ast.IndexExpr:
			e = x.X
		case *ast.StarExpr:
			e = x.X
		default:
			return shared[p.obj(e)]
		}
	}
}

// aliases: e is the pooled value or a slice of its memory. A call that copies, or a string made from it, is not.
func (p *pkg) aliases(e ast.Expr, shared map[types.Object]bool) bool {
	switch e := ast.Unparen(e).(type) {
	case *ast.Ident:
		return shared[p.TypesInfo.ObjectOf(e)]
	case *ast.SliceExpr:
		return p.aliases(e.X, shared)
	case *ast.StarExpr:
		return p.aliases(e.X, shared)
	case *ast.SelectorExpr: // buf.B
		_, slice := p.TypesInfo.TypeOf(e).Underlying().(*types.Slice)
		return slice && p.aliases(e.X, shared)
	case *ast.CallExpr: // buf.Bytes(), buf.AvailableBuffer()
		s, ok := e.Fun.(*ast.SelectorExpr)
		if !ok || len(e.Args) != 0 || !p.aliases(s.X, shared) || p.TypesInfo.TypeOf(e) == nil {
			return false
		}
		_, slice := p.TypesInfo.TypeOf(e).Underlying().(*types.Slice)
		return slice
	}
	return false
}

// AppendShared reports an append to a slice that something else holds, when the result goes somewhere else.
var AppendShared = newAnalyzer("appendshared", "a-slice-shares-its-backing-array",
	"append writes into the spare capacity, so two results of append(stored, x) can be one array", appendShared)

func appendShared(p *pkg) {
	p.inspect(func(n ast.Node) bool {
		check := func(e ast.Expr, target string) {
			c, ok := ast.Unparen(e).(*ast.CallExpr)
			if !ok || !p.builtin(c, "append") || len(c.Args) < 2 {
				return
			}
			base := ast.Unparen(c.Args[0])
			if s, ok := base.(*ast.SliceExpr); ok {
				if s.Slice3 {
					return
				}
				base = ast.Unparen(s.X)
			}
			if types.ExprString(base) == target {
				return
			}
			switch b := base.(type) {
			case *ast.SelectorExpr:
				if v, ok := p.TypesInfo.Uses[b.Sel].(*types.Var); !ok || p.localStruct(b) && v.IsField() {
					return
				}
			case *ast.Ident:
				if v, ok := p.TypesInfo.Uses[b].(*types.Var); !ok || v.Parent() != p.Pkg.Scope() {
					return
				}
			default:
				return
			}
			p.reportf(c.Pos(), "append can write into the spare capacity of %s, which others hold; use slices.Concat", types.ExprString(base))
		}
		switch n := n.(type) {
		case *ast.AssignStmt:
			if len(n.Lhs) == len(n.Rhs) {
				for i, r := range n.Rhs {
					check(r, types.ExprString(n.Lhs[i]))
				}
			}
		case *ast.ReturnStmt:
			for _, r := range n.Results {
				check(r, "")
			}
		case *ast.CallExpr:
			for _, a := range n.Args {
				check(a, "")
			}
		case *ast.KeyValueExpr:
			check(n.Value, "")
		}
		return true
	})
}

// localStruct: x.f, where x is a struct value declared in this function, so nothing else holds its fields yet.
func (p *pkg) localStruct(s *ast.SelectorExpr) bool {
	v, ok := p.obj(s.X).(*types.Var)
	if !ok || v.Parent() == p.Pkg.Scope() || pointer(v.Type()) {
		return false
	}
	_, isStruct := v.Type().Underlying().(*types.Struct)
	path := p.around(s)
	for _, n := range path {
		if f, ok := n.(*ast.FuncDecl); ok {
			return isStruct && f.Body.Pos() < v.Pos() && v.Pos() < f.Body.End()
		}
	}
	return false
}

// RangeCopy reports a write to a field of the loop's copy that nothing reads afterwards.
var RangeCopy = newAnalyzer("rangecopy", "a-slice-shares-its-backing-array",
	"the value of a range loop is a copy, so a write to its field is lost", rangeCopy)

func rangeCopy(p *pkg) {
	p.inspect(func(n ast.Node) bool {
		loop, ok := n.(*ast.RangeStmt)
		if !ok || loop.Value == nil || loop.Tok != token.DEFINE {
			return true
		}
		v := p.obj(loop.Value)
		if v == nil {
			return true
		}
		if _, ok := v.Type().Underlying().(*types.Struct); !ok {
			return true
		}
		own(loop.Body, func(n ast.Node) bool {
			var target ast.Expr
			switch n := n.(type) {
			case *ast.AssignStmt:
				target = n.Lhs[0]
			case *ast.IncDecStmt:
				target = n.X
			}
			s, ok := target.(*ast.SelectorExpr)
			if !ok || p.obj(s.X) != v {
				return true
			}
			read := false
			ast.Inspect(loop.Body, func(m ast.Node) bool {
				if id, ok := m.(*ast.Ident); ok && p.TypesInfo.Uses[id] == v && id.Pos() > n.End() {
					read = true
				}
				if u, ok := m.(*ast.UnaryExpr); ok && u.Op == token.AND && p.uses(u.X, v) {
					read = true
				}
				return !read
			})
			if !read {
				p.reportf(n.Pos(), "%s is a copy of the element, so this write is lost; index the slice", v.Name())
			}
			return true
		})
		return true
	})
}
