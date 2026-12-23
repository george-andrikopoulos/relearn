package rules

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"regexp"
	"slices"
	"strings"

	"golang.org/x/tools/go/analysis/passes/buildssa"
	"golang.org/x/tools/go/ssa"
)

// ClaimedLen reports a make whose size was read from the input and compared with nothing.
var ClaimedLen = newAnalyzer("claimedlen", "an-announced-length-is-a-claim",
	"a length from the other side reserves memory before one byte of the data came", claimedLen, needs(buildssa.Analyzer))

func claimedLen(p *pkg) {
	for _, f := range p.ResultOf[buildssa.Analyzer].(*buildssa.SSA).SrcFuncs {
		for _, b := range f.Blocks {
			for _, i := range b.Instrs {
				var sizes []ssa.Value
				switch m := i.(type) {
				case *ssa.MakeSlice:
					sizes = []ssa.Value{m.Len, m.Cap}
				case *ssa.Call:
					if f := m.Call.StaticCallee(); f != nil && slices.Contains([]string{"(*bytes.Buffer).Grow", "(*strings.Builder).Grow"}, f.String()) {
						sizes = m.Call.Args[1:]
					}
				}
				m := i
				for _, size := range sizes {
					chain := map[ssa.Value]bool{}
					if announced(size, chain) && !compared(chain) {
						p.reportf(m.Pos(), "this size was read from the input and nothing compared it with a limit; refuse a large one first")
						break
					}
				}
			}
		}
	}
}

// announced follows a size back to a 32 or 64 bit read of encoding/binary, and collects what it passed.
func announced(v ssa.Value, chain map[ssa.Value]bool) bool {
	if chain[v] {
		return false
	}
	chain[v] = true
	switch v := v.(type) {
	case *ssa.Convert:
		return announced(v.X, chain)
	case *ssa.ChangeType:
		return announced(v.X, chain)
	case *ssa.UnOp:
		f, ok := v.X.(*ssa.FieldAddr)
		return ok && v.Op == token.MUL && is(f.X.Type(), "net/http", "Request") &&
			f.X.Type().Underlying().(*types.Pointer).Elem().Underlying().(*types.Struct).Field(f.Field).Name() == "ContentLength"
	case *ssa.Extract:
		return announced(v.Tuple, chain)
	case *ssa.BinOp:
		if v.Op == token.AND || v.Op == token.REM || v.Op == token.SHR || v.Op == token.QUO {
			return false
		}
		x, y := announced(v.X, chain), announced(v.Y, chain)
		return x || y
	case *ssa.Phi:
		found := false
		for _, e := range v.Edges {
			found = announced(e, chain) || found
		}
		return found
	case *ssa.Call:
		var o types.Object
		if v.Call.IsInvoke() {
			o = v.Call.Method
		} else if f := v.Call.StaticCallee(); f != nil {
			o = f.Object()
		}
		if o == nil || o.Pkg() == nil {
			return false
		}
		if o.Pkg().Path() == "strconv" { // a length that came as text
			return slices.Contains([]string{"Atoi", "ParseInt", "ParseUint"}, o.Name())
		}
		return o.Pkg().Path() == "encoding/binary" &&
			slices.Contains([]string{"Uint32", "Uint64", "Uvarint", "Varint", "ReadUvarint", "ReadVarint"}, o.Name())
	}
	return false
}

func fieldCompared(fn *ssa.Function, f *ssa.FieldAddr) bool {
	for _, b := range fn.Blocks {
		for _, i := range b.Instrs {
			o, ok := i.(*ssa.BinOp)
			if !ok || !slices.Contains([]token.Token{token.LSS, token.LEQ, token.GTR, token.GEQ}, o.Op) {
				continue
			}
			for _, side := range []ssa.Value{o.X, o.Y} {
				if load, ok := side.(*ssa.UnOp); ok {
					if g, ok := load.X.(*ssa.FieldAddr); ok && g.X == f.X && g.Field == f.Field {
						return true
					}
				}
			}
		}
	}
	return false
}

// compared: one of the values takes part in an ordering, or in a call of min.
func compared(chain map[ssa.Value]bool) bool {
	for v := range chain {
		if load, ok := v.(*ssa.UnOp); ok { // each use of a field loads it again
			if f, ok := load.X.(*ssa.FieldAddr); ok && fieldCompared(load.Parent(), f) {
				return true
			}
		}
		if v.Referrers() == nil {
			continue
		}
		for _, r := range *v.Referrers() {
			switch r := r.(type) {
			case *ssa.BinOp:
				if slices.Contains([]token.Token{token.LSS, token.LEQ, token.GTR, token.GEQ}, r.Op) {
					return true
				}
			case *ssa.Call:
				if b, ok := r.Call.Value.(*ssa.Builtin); ok && b.Name() == "min" {
					return true
				}
			}
		}
	}
	return false
}

const intTag = "an-integer-conversion-wraps-silently"

// LenOverflow reports a bounds check that adds an unchecked number before it compares.
var LenOverflow = newAnalyzer("lenoverflow", intTag,
	"len(b) < 8+n wraps for a huge n, and len(b) < int(n) can compare with a negative number", lenOverflow)

func lenOverflow(p *pkg) {
	p.inspect(func(n ast.Node) bool {
		b, ok := n.(*ast.BinaryExpr)
		if !ok || !slices.Contains([]token.Token{token.LSS, token.LEQ, token.GTR, token.GEQ}, b.Op) {
			return true
		}
		for _, side := range [][2]ast.Expr{{b.X, b.Y}, {b.Y, b.X}} {
			if !p.length(side[0]) {
				continue
			}
			if e := p.wide(side[1]); e != nil {
				p.reportf(b.Pos(), "%s can wrap before this comparison; subtract the known part from the length, and compare in the unsigned type", types.ExprString(e))
			}
		}
		return true
	})
}

func (p *pkg) length(e ast.Expr) bool {
	c, ok := ast.Unparen(e).(*ast.CallExpr)
	if !ok {
		return false
	}
	if p.builtin(c, "len") {
		return true
	}
	return len(c.Args) == 1 && p.TypesInfo.Types[c.Fun].IsType() && p.length(c.Args[0])
}

// wide: e converts a 32 or 64 bit unsigned number to a signed one, or adds to an unsigned number.
func (p *pkg) wide(e ast.Expr) ast.Expr {
	e = ast.Unparen(e)
	if p.constant(e) {
		return nil
	}
	switch x := e.(type) {
	case *ast.BinaryExpr:
		if (x.Op == token.ADD || x.Op == token.MUL) && hasInfo(p.TypesInfo.TypeOf(x), types.IsUnsigned) && big(p.TypesInfo.TypeOf(x)) &&
			!p.fromLen(x.X) && !p.fromLen(x.Y) {
			return x
		}
		if w := p.wide(x.X); w != nil {
			return w
		}
		return p.wide(x.Y)
	case *ast.CallExpr:
		if len(x.Args) == 1 && p.TypesInfo.Types[x.Fun].IsType() {
			from, to := p.TypesInfo.TypeOf(x.Args[0]), p.TypesInfo.TypeOf(x)
			if hasInfo(from, types.IsUnsigned) && big(from) && hasInfo(to, types.IsInteger) && !hasInfo(to, types.IsUnsigned) && !p.constant(x.Args[0]) {
				return x
			}
		}
	}
	return nil
}

func (p *pkg) fromLen(e ast.Expr) (yes bool) {
	ast.Inspect(e, func(n ast.Node) bool {
		c, ok := n.(*ast.CallExpr)
		yes = yes || ok && p.builtin(c, "len")
		return true
	})
	return yes
}

func big(t types.Type) bool {
	b, ok := t.Underlying().(*types.Basic)
	return ok && slices.Contains([]types.BasicKind{types.Uint, types.Uint32, types.Uint64, types.Uintptr}, b.Kind())
}

// FloatDuration reports time.Duration(f) * time.Second, which cuts f to a whole number first.
var FloatDuration = newAnalyzer("floatduration", intTag,
	"time.Duration(1.5) * time.Second is one second", floatDuration)

func floatDuration(p *pkg) {
	p.inspect(func(n ast.Node) bool {
		b, ok := n.(*ast.BinaryExpr)
		if !ok || b.Op != token.MUL {
			return true
		}
		for _, side := range [][2]ast.Expr{{b.X, b.Y}, {b.Y, b.X}} {
			c, ok := ast.Unparen(side[0]).(*ast.CallExpr)
			if !ok || len(c.Args) != 1 || !p.TypesInfo.Types[c.Fun].IsType() || !is(p.TypesInfo.TypeOf(c), "time", "Duration") {
				continue
			}
			if hasInfo(p.TypesInfo.TypeOf(c.Args[0]), types.IsFloat) && p.constant(side[1]) {
				p.reportf(b.Pos(), "the conversion drops the fraction before the multiplication; write time.Duration(%s * float64(%s))",
					types.ExprString(c.Args[0]), types.ExprString(side[1]))
			}
		}
		return true
	})
}

const enumTag = "an-iota-constant-is-not-a-closed-set"

// enum gives the values of a set of states: a defined integer type with at least two constants that count up
// from 0 or 1. Bit flags, durations and error numbers do not.
func enum(t types.Type) (map[int64]*types.Const, *types.Named) {
	n, ok := types.Unalias(t).(*types.Named)
	if !ok || !hasInfo(n, types.IsInteger) || n.Obj().Pkg() == nil {
		return nil, nil
	}
	switch path := n.Obj().Pkg().Path(); {
	case path == "os", path == "time", path == "syscall", strings.HasPrefix(path, "golang.org/x/sys"):
		return nil, nil
	}
	values := map[int64]*types.Const{}
	scope := n.Obj().Pkg().Scope()
	for _, name := range scope.Names() {
		c, ok := scope.Lookup(name).(*types.Const)
		if !ok || !types.Identical(c.Type(), n) {
			continue
		}
		v, ok := constant.Int64Val(c.Val())
		if !ok {
			return nil, nil
		}
		if old := values[v]; old == nil || c.Pos() < old.Pos() {
			values[v] = c
		}
	}
	if len(values) < 2 {
		return nil, nil
	}
	lo := int64(0)
	if values[0] == nil {
		lo = 1
	}
	for i := range int64(len(values)) {
		if values[lo+i] == nil {
			return nil, nil
		}
	}
	return values, n
}

var unsetName = regexp.MustCompile(`(?i)(unknown|unset|undefined|undetermined|unspecified|uninitiali[sz]ed|invalid|illegal|none|nil|null|zero|empty|missing|bad|no[A-Z_].*|not[A-Z_].*|default)`)

// EnumZero reports a set of states whose zero value is one of the real states.
var EnumZero = newAnalyzer("enumzero", enumTag,
	"a field that nobody set holds the constant 0, so that constant means unset", func(p *pkg) {
		for _, name := range p.Pkg.Scope().Names() {
			t, ok := p.Pkg.Scope().Lookup(name).(*types.TypeName)
			if !ok || t.IsAlias() {
				continue
			}
			if values, _ := enum(t.Type()); values[0] != nil && !unsetName.MatchString(values[0].Name()) {
				p.reportf(values[0].Pos(), "a forgotten %s is silently %s; let the constant 0 mean unset", t.Name(), values[0].Name())
			}
		}
	})

// EnumConv reports a number that becomes a state where nothing can refuse it.
var EnumConv = newAnalyzer("enumconv", enumTag,
	"State(42) compiles, so a number becomes a state only in a function that can refuse it", enumConv)

func enumConv(p *pkg) {
	refuses := func(t *ast.FuncType) bool {
		if t.Results == nil {
			return false
		}
		for _, r := range t.Results.List {
			if rt := p.TypesInfo.TypeOf(r.Type); isError(rt) || hasInfo(rt, types.IsBoolean) {
				return true
			}
		}
		return false
	}
	p.functions(func(f function) {
		own(f.body, func(n ast.Node) bool {
			c, ok := n.(*ast.CallExpr)
			if !ok || len(c.Args) != 1 || !p.TypesInfo.Types[c.Fun].IsType() || p.constant(c) {
				return true
			}
			values, t := enum(p.TypesInfo.TypeOf(c))
			if values == nil || !hasInfo(p.TypesInfo.TypeOf(c.Args[0]), types.IsInteger) || types.Identical(p.TypesInfo.TypeOf(c.Args[0]), t) {
				return true
			}
			if !refuses(f.typ) {
				p.reportf(c.Pos(), "any number becomes a %s here, and this function cannot refuse one; parse it in a function that returns an error", t.Obj().Name())
			}
			return true
		})
	})
	p.inspect(func(n ast.Node) bool {
		if r, ok := n.(*ast.ReturnStmt); ok && p.fails(r) {
			return false // return 0, err
		}
		e, ok := n.(ast.Expr)
		if !ok {
			return true
		}
		tv := p.TypesInfo.Types[e]
		if tv.Value == nil || tv.Type == nil {
			return true
		}
		if _, isConst := p.obj(e).(*types.Const); isConst {
			return true
		}
		values, t := enum(tv.Type)
		if values == nil {
			return true
		}
		for _, a := range p.around(e) { // the declaration of the constants themselves, and shifts and masks
			switch a := a.(type) {
			case *ast.GenDecl:
				if a.Tok == token.CONST {
					return false
				}
			case *ast.BinaryExpr:
				return true
			}
		}
		if v, ok := constant.Int64Val(tv.Value); ok && values[v] == nil {
			p.reportf(e.Pos(), "%s is not one of the constants of %s", types.ExprString(e), t.Obj().Name())
			return false
		}
		return true
	})
}

// EnumDecode reports a state in a decoded struct whose type refuses no number.
var EnumDecode = newAnalyzer("enumdecode", enumTag,
	"a decoder writes any number into a state unless the type has its own Unmarshal method", func(p *pkg) {
		p.inspect(func(n ast.Node) bool {
			s, ok := n.(*ast.StructType)
			if !ok {
				return true
			}
			for _, f := range s.Fields.List {
				if f.Tag == nil || !regexp.MustCompile(`\b(json|yaml|toml|xml|db|form|query|uri|bson|msgpack):"[^-]`).MatchString(f.Tag.Value) {
					continue
				}
				t := p.TypesInfo.TypeOf(f.Type)
				if ptr, ok := t.(*types.Pointer); ok {
					t = ptr.Elem()
				}
				values, e := enum(t)
				if values == nil {
					continue
				}
				own := false
				for _, m := range []string{"UnmarshalJSON", "UnmarshalText", "UnmarshalYAML", "UnmarshalJSONFrom", "UnmarshalBinary", "Scan"} {
					own = own || method(e, m) != nil
				}
				if !own {
					p.reportf(f.Pos(), "a decoder puts any number into this %s; give the type an UnmarshalText or UnmarshalJSON that refuses unknown values", e.Obj().Name())
				}
			}
			return true
		})
	})
