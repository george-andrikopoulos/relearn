package rules

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"regexp"
	"slices"
	"strings"
	"unicode"
)

func (p *pkg) callExprs(f func(*ast.CallExpr)) {
	p.inspect(func(n ast.Node) bool {
		if c, ok := n.(*ast.CallExpr); ok {
			f(c)
		}
		return true
	})
}

func (p *pkg) text(e ast.Expr) (string, bool) {
	v := p.TypesInfo.Types[e].Value
	if v == nil || v.Kind() != constant.String {
		return "", false
	}
	return constant.StringVal(v), true
}

// lastName is the name that a reader sees last: Host for u.Host and for u.Host().
func lastName(e ast.Expr) string {
	switch e := ast.Unparen(e).(type) {
	case *ast.Ident:
		return e.Name
	case *ast.SelectorExpr:
		return e.Sel.Name
	case *ast.CallExpr:
		return lastName(e.Fun)
	case *ast.StarExpr:
		return lastName(e.X)
	}
	return ""
}

func isTime(t types.Type) bool {
	if t == nil {
		return false
	}
	_, ptr := types.Unalias(t).(*types.Pointer)
	return !ptr && is(t, "time", "Time")
}

func holdsTime(t types.Type) bool {
	if isTime(t) {
		return true
	}
	switch u := t.Underlying().(type) {
	case *types.Struct:
		for f := range u.Fields() {
			if holdsTime(f.Type()) {
				return true
			}
		}
	case *types.Array:
		return holdsTime(u.Elem())
	}
	return false
}

// TimeKey reports a time as a map key, in a comparison of structs, and behind a pointer.
var TimeKey = newAnalyzer("timekey", "a-time-is-compared-with-equal",
	"== on a time also compares its location and its monotonic reading", func(p *pkg) {
		p.inspect(func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.MapType:
				if t := p.TypesInfo.TypeOf(n.Key); t != nil && holdsTime(t) {
					p.reportf(n.Key.Pos(), "one instant has several keys here; use t.UTC().Round(0) of one helper, or UnixNano, as the key")
				}
			case *ast.BinaryExpr:
				if n.Op != token.EQL && n.Op != token.NEQ || p.isNil(n.X) || p.isNil(n.Y) {
					return true
				}
				t := p.TypesInfo.TypeOf(n.X)
				if t == nil {
					return true
				}
				_, ptr := types.Unalias(t).(*types.Pointer)
				switch {
				case ptr && is(t, "time", "Time"):
					p.reportf(n.OpPos, "this compares two addresses; test for nil and then call Equal")
				case !ptr && !isTime(t) && holdsTime(t):
					p.reportf(n.OpPos, "this struct holds a time, and == also compares its location and its monotonic reading; compare the fields, and the time with Equal")
				}
			case *ast.CallExpr:
				if p.calls(n, "reflect.DeepEqual") {
					for _, a := range n.Args {
						if t := p.TypesInfo.TypeOf(a); t != nil && holdsTime(t) {
							p.reportf(n.Pos(), "DeepEqual also compares the location and the monotonic reading of a time; use Equal")
							break
						}
					}
				}
			}
			return true
		})
	})

// TrimSet reports a word given as a set of characters.
var TrimSet = newAnalyzer("trimset", "a-trim-takes-a-set-of-characters",
	"Trim, TrimLeft and TrimRight take a set of characters and not a prefix", func(p *pkg) {
		p.callExprs(func(c *ast.CallExpr) {
			if !p.calls(c, "strings.Trim", "strings.TrimLeft", "strings.TrimRight", "bytes.Trim", "bytes.TrimLeft", "bytes.TrimRight") {
				return
			}
			set, ok := p.text(c.Args[1])
			if !ok || len(set) < 2 || len(set) >= 16 {
				return
			}
			if strings.ContainsFunc(set, unicode.IsLetter) && len(slices.Compact([]rune(strings.ToLower(set)))) > 1 {
				p.reportf(c.Args[1].Pos(), "each letter of %q is removed on its own, again and again; use CutPrefix or CutSuffix, or name the class in TrimFunc", set)
			}
		})
	})

var hostName = regexp.MustCompile(`(?i)(^|_|\.)(host|hostname|ip|ipaddr|addr|address|bindaddr)$|(Host|HostName|Hostname|IP|Addr|Address)$`)

// HostJoin reports host + ":" + port, in both spellings.
var HostJoin = newAnalyzer("hostjoin", "an-address-is-joined-by-the-library",
	"an IPv6 host needs brackets", func(p *pkg) {
		const text = "an IPv6 host gives too many colons here; use net.JoinHostPort"
		p.inspect(func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.BinaryExpr:
				if s, ok := p.text(n.Y); ok && n.Op == token.ADD && strings.HasPrefix(s, ":") && !strings.HasPrefix(s, ": ") && (s == ":" || s[1] >= '0' && s[1] <= '9') {
					x := n.X
					if b, ok := ast.Unparen(x).(*ast.BinaryExpr); ok {
						x = b.Y // "http://" + host + ":"
					}
					if _, isText := p.text(x); !isText && hostName.MatchString(lastName(x)) {
						p.reportf(n.Pos(), text)
					}
				}
			case *ast.CallExpr:
				if !p.calls(n, "fmt.Sprintf") || len(n.Args) < 2 {
					return true
				}
				format, _ := p.text(n.Args[0])
				before, _, found := strings.Cut(format, "%s:%")
				if !found {
					return true
				}
				if at := 1 + strings.Count(strings.ReplaceAll(before, "%%", ""), "%"); at < len(n.Args) && hostName.MatchString(lastName(n.Args[at])) {
					p.reportf(n.Pos(), text)
				}
			}
			return true
		})
	})

// SplitEmpty reports a split of an optional text that nobody tested for being empty.
var SplitEmpty = newAnalyzer("splitempty", "an-empty-string-splits-into-one-element",
	`strings.Split("", ",") has one element`, func(p *pkg) {
		p.functions(func(f function) {
			own(f.body, func(n ast.Node) bool {
				c, ok := n.(*ast.CallExpr)
				if !ok || !p.calls(c, "strings.Split", "strings.SplitSeq") {
					return true
				}
				if sep, _ := p.text(c.Args[1]); sep != "," && sep != ";" && sep != " " {
					return true
				}
				if _, isText := p.text(c.Args[0]); isText || p.testsEmpty(f, ast.Unparen(c.Args[0])) {
					return true
				}
				if e := ast.Unparen(c.Args[0]); p.optional(e) || p.looped(f, c) {
					p.reportf(c.Pos(), "when this text is empty the result is one empty item; use strings.FieldsFunc, or test for \"\" first")
				}
				return true
			})
		})
	})

// optional: the environment or a flag.
func (p *pkg) optional(e ast.Expr) bool {
	if c, ok := e.(*ast.CallExpr); ok {
		return p.calls(c, "os.Getenv") || strings.Contains(strings.ToLower(lastName(c)), "getenv")
	}
	s, ok := e.(*ast.StarExpr)
	return ok && p.obj(s.X) != nil && p.obj(s.X).Parent() == p.Pkg.Scope() // *flagName
}

// looped: the items are used one by one in this function.
func (p *pkg) looped(f function, c *ast.CallExpr) (found bool) {
	for _, n := range p.around(c) {
		switch n := n.(type) {
		case *ast.RangeStmt:
			return n.X == c && !p.skipsEmpty(n)
		case *ast.BlockStmt:
			return false
		}
	}
	return false
}

func (p *pkg) skipsEmpty(n ast.Node) (yes bool) {
	ast.Inspect(n, func(m ast.Node) bool {
		if b, ok := m.(*ast.BinaryExpr); ok {
			x, okX := p.text(b.X)
			y, okY := p.text(b.Y)
			yes = yes || okX && x == "" || okY && y == ""
			if c, ok := ast.Unparen(b.X).(*ast.CallExpr); ok && p.builtin(c, "len") {
				yes = true
			}
		}
		if s, ok := m.(*ast.CaseClause); ok {
			for _, e := range s.List {
				if t, ok := p.text(e); ok && t == "" {
					yes = true
				}
			}
		}
		return !yes
	})
	return yes
}

func (p *pkg) testsEmpty(f function, e ast.Expr) (yes bool) {
	want := types.ExprString(e)
	ast.Inspect(f.outer(), func(n ast.Node) bool {
		if b, ok := n.(*ast.BinaryExpr); ok {
			for _, side := range []ast.Expr{b.X, b.Y} {
				if c, ok := ast.Unparen(side).(*ast.CallExpr); ok && len(c.Args) == 1 && p.builtin(c, "len") {
					side = c.Args[0]
				}
				yes = yes || types.ExprString(ast.Unparen(side)) == want
			}
		}
		return !yes
	})
	return yes
}

// StartWait reports a process that this function starts, and that nobody can wait for.
var StartWait = newAnalyzer("startwait", "a-started-process-is-waited-for",
	"a process stays in the table until Wait", func(p *pkg) {
		p.functions(func(f function) {
			own(f.body, func(n ast.Node) bool {
				c, ok := n.(*ast.CallExpr)
				if !ok || !p.calls(c, "os/exec.Cmd.Start") {
					return true
				}
				s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr)
				if !ok {
					return true
				}
				if o := p.obj(s.X); o != nil && o.Pos() >= f.outer().Pos() && !p.waited(f.outer(), o) {
					p.reportf(c.Pos(), "nothing calls %s.Wait, so the process stays in the table after it ended, and its exit status is lost", o.Name())
				}
				return true
			})
		})
	})

// waited: Wait is called, or the command goes to somebody who can call it.
func (p *pkg) waited(body ast.Node, o types.Object) (yes bool) {
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.SelectorExpr:
			if p.obj(n.X) == o {
				yes = yes || n.Sel.Name == "Wait"
				return false
			}
		case *ast.CallExpr:
			yes = yes || slices.ContainsFunc(n.Args, func(a ast.Expr) bool { return p.obj(a) == o })
		case *ast.ReturnStmt:
			yes = yes || slices.ContainsFunc(n.Results, func(a ast.Expr) bool { return p.obj(a) == o })
		case *ast.KeyValueExpr:
			yes = yes || p.obj(n.Value) == o
		case *ast.CompositeLit:
			yes = yes || slices.ContainsFunc(n.Elts, func(a ast.Expr) bool { return p.obj(a) == o })
		case *ast.SendStmt:
			yes = yes || p.obj(n.Value) == o
		case *ast.AssignStmt:
			for i, r := range n.Rhs {
				if p.obj(r) == o && i < len(n.Lhs) {
					if l, ok := n.Lhs[i].(*ast.Ident); !ok || l.Name != "_" {
						yes = true
					}
				}
			}
		}
		return !yes
	})
	return yes
}

var (
	timeName = regexp.MustCompile(`(?i)(timeout|interval|ttl|delay|backoff|deadline|expiry)$`)
	number   = types.IsInteger | types.IsFloat
)

// TimeUnit reports a number for a time whose name says no unit, and a Duration that JSON reads as nanoseconds.
var TimeUnit = newAnalyzer("timeunit", "a-duration-keeps-its-unit",
	"a number for a time needs its unit", func(p *pkg) {
		check := func(names []*ast.Ident, t types.Type) {
			b, ok := types.Unalias(t).(*types.Basic)
			if !ok || b.Info()&number == 0 {
				return
			}
			for _, id := range names {
				if timeName.MatchString(id.Name) {
					p.reportf(id.Pos(), "nothing says the unit of %s; make it a time.Duration, or name the unit: %sSeconds", id.Name, id.Name)
				}
			}
		}
		p.inspect(func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.Field:
				t := p.TypesInfo.TypeOf(n.Type)
				if t == nil {
					return true
				}
				check(n.Names, t)
				if n.Tag != nil && strings.Contains(n.Tag.Value, `json:"`) && !strings.Contains(n.Tag.Value, `json:"-"`) && !strings.Contains(n.Tag.Value, "format:") && is(t, "time", "Duration") {
					p.reportf(n.Type.Pos(), "encoding/json reads 30 here as 30 nanoseconds and refuses \"30s\"; give it a type with UnmarshalText")
				}
			case *ast.ValueSpec:
				for _, id := range n.Names {
					if o := p.TypesInfo.ObjectOf(id); o != nil && n.Type != nil {
						check([]*ast.Ident{id}, o.Type())
					}
				}
			case *ast.CallExpr:
				if f := p.callee(n); f != nil && f.Name() == "GetNanos" && f.Signature().Recv() != nil && is(f.Signature().Recv().Type(), "google.golang.org/protobuf/types/known/timestamppb", "Timestamp") {
					p.reportf(n.Pos(), "GetNanos is the part below one second; use AsTime")
				}
			}
			return true
		})
	})

// RemotePath reports a name with the separator of this system where another system reads it.
var RemotePath = newAnalyzer("remotepath", "filepath-is-for-this-machine-only",
	"filepath writes a backslash on Windows", func(p *pkg) {
		local := func(f function, e ast.Expr) bool {
			e = ast.Unparen(e)
			if o := p.obj(e); o != nil && f.body != nil {
				var from ast.Expr
				ast.Inspect(f.outer(), func(n ast.Node) bool {
					if a, ok := n.(*ast.AssignStmt); ok && len(a.Lhs) == len(a.Rhs) && a.Pos() < e.Pos() {
						for i, l := range a.Lhs {
							if p.obj(l) == o {
								from = a.Rhs[i]
							}
						}
					}
					return true
				})
				if from != nil {
					e = ast.Unparen(from)
				}
			}
			c, ok := e.(*ast.CallExpr)
			return ok && p.calls(c, "path/filepath.Join", "path/filepath.Clean", "path/filepath.Rel", "path/filepath.Dir", "path/filepath.FromSlash")
		}
		const text = "on Windows this name gets backslashes, and %s wants slashes; build it with path.Join, or pass it through filepath.ToSlash"
		p.functions(func(f function) {
			own(f.body, func(n ast.Node) bool {
				switch n := n.(type) {
				case *ast.CallExpr:
					where := ""
					switch {
					case p.calls(n, "embed.FS.Open", "embed.FS.ReadFile", "embed.FS.ReadDir", "io/fs.FS.Open", "io/fs.ReadFile", "io/fs.ReadDir", "io/fs.Sub", "io/fs.Stat", "io/fs.WalkDir", "io/fs.Glob"):
						where = "an fs.FS"
					case p.calls(n, "net/url.JoinPath", "net/url.URL.JoinPath", "net/url.Parse", "net/http.NewRequest", "net/http.NewRequestWithContext", "net/http.Redirect"):
						where = "a URL"
					case p.calls(n, "archive/zip.Writer.Create"):
						where = "an archive"
					default:
						return true
					}
					for _, a := range n.Args {
						if local(f, a) {
							p.reportf(a.Pos(), text, where)
						}
					}
				case *ast.AssignStmt:
					if len(n.Lhs) != len(n.Rhs) {
						return true
					}
					for i, l := range n.Lhs {
						s, ok := l.(*ast.SelectorExpr)
						if ok && p.slashed(p.TypesInfo.TypeOf(s.X), s.Sel.Name) && local(f, n.Rhs[i]) {
							p.reportf(n.Rhs[i].Pos(), text, "this field")
						}
					}
				case *ast.CompositeLit:
					for _, e := range n.Elts {
						if kv, ok := e.(*ast.KeyValueExpr); ok && p.slashed(p.TypesInfo.TypeOf(n), types.ExprString(kv.Key)) && local(f, kv.Value) {
							p.reportf(kv.Value.Pos(), text, "this field")
						}
					}
				}
				return true
			})
		})
	})

func (p *pkg) slashed(t types.Type, field string) bool {
	return field == "Name" && (is(t, "archive/tar", "Header") || is(t, "archive/zip", "FileHeader")) || field == "Path" && is(t, "net/url", "URL")
}
