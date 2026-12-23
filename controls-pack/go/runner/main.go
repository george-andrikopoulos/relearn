// Command runner judges the cases. Every `hit:` comment names a check, and that check must report that line.
// Every other file must be silent under the whole configuration. It prints one line for each rule.
package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
)

type finding struct {
	check, file, text string
	line              int
}

type mark struct {
	file, kind, want, name string // name: the test that must fail
	line                   int
}

var (
	funcName = regexp.MustCompile(`^func ((?:Test|Fuzz)\w+)`)
	testName = regexp.MustCompile(`(?m)^func ((?:Test|Fuzz)(Hit|Clean)\w+)`)
	position = regexp.MustCompile(`^(.*):(\d+):\d+$`)
	bad      = map[string][]string{} // by rule
	counts   = map[string]int{}
	totals   = map[string]int{}
)

func main() {
	if len(os.Args) != 3 {
		fmt.Fprintln(os.Stderr, "usage: runner <golangci-lint> <relearnvet>")
		os.Exit(2)
	}
	tags, err := filepath.Glob("cases/*")
	check(err)
	var marks []mark
	for _, t := range tags {
		files, err := filepath.Glob(t + "/*.go")
		check(err)
		for _, need := range []string{"hit.go", "clean.go"} {
			if !slices.Contains(files, filepath.Join(t, need)) {
				fail(filepath.Base(t), "no %s", need)
			}
		}
		for _, f := range files {
			marks = append(marks, read(f)...)
		}
		if old := filepath.Join(t, "hit_module"); exists(old) {
			module(old, append(read(filepath.Join(old, "hit.go")), read(filepath.Join(old, "hit_other.go"))...))
		}
	}
	lints(marks)
	compiles(marks)
	tests(tags, marks)
	table(tags, marks)
	broken := 0
	for _, t := range tags {
		tag := filepath.Base(t)
		verdict := "ok  "
		if len(bad[tag]) > 0 {
			verdict = "FAIL"
			broken++
		}
		fmt.Printf("%s %s (%d checks)\n", verdict, tag, counts[tag])
		for _, b := range bad[tag] {
			fmt.Println("     " + b)
		}
	}
	for _, b := range bad["held"] {
		broken++
		fmt.Println("FAIL held:", b)
	}
	fmt.Printf("%d rules, %d disagree. Reported as named: %d lints, %d compile errors, %d failing tests. Silent: every clean case, %d passing tests\n",
		len(tags), broken, totals["lint"], totals["compile"], totals["test"], totals["clean"])
	if broken > 0 {
		os.Exit(1)
	}
}

func exists(path string) bool { _, err := os.Stat(path); return err == nil }

func check(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, "runner:", err)
		os.Exit(2)
	}
}

func fail(tag, format string, args ...any) { bad[tag] = append(bad[tag], fmt.Sprintf(format, args...)) }

func pass(tag, kind string) { counts[tag]++; totals[kind]++ }

func ruleOf(file string) string {
	parts := strings.Split(filepath.ToSlash(file), "/")
	if parts[0] == "cases" {
		return parts[1]
	}
	return "held"
}

func read(file string) (marks []mark) {
	b, err := os.ReadFile(file)
	check(err)
	s := bufio.NewScanner(bytes.NewReader(b))
	for n := 1; s.Scan(); n++ {
		code, want, ok := strings.Cut(s.Text(), "// hit: ")
		if !ok {
			continue
		}
		m := mark{file: file, line: n}
		if kind, rest, _ := strings.Cut(want, " "); slices.Contains([]string{"compile", "test", "race", "fuzz"}, kind) {
			m.kind, m.want = kind, rest
			if f := funcName.FindStringSubmatch(code); f != nil {
				m.name = f[1]
			}
			marks = append(marks, m)
			continue
		}
		for _, w := range strings.Fields(want) {
			m.kind, m.want = "lint", w
			marks = append(marks, m)
		}
	}
	check(s.Err())
	return marks
}

func run(name string, args ...string) (string, error) {
	out, err := exec.Command(name, args...).CombinedOutput()
	if _, exited := errors.AsType[*exec.ExitError](err); err != nil && !exited {
		check(err)
	}
	return string(out), err
}

func rel(path string) string {
	wd, err := os.Getwd()
	check(err)
	if r, err := filepath.Rel(wd, path); err == nil && filepath.IsAbs(path) {
		return r
	}
	return filepath.Clean(path)
}

// module runs relearnvet in a case that is a module of its own.
func module(dir string, marks []mark) {
	cmd := exec.Command("go", "vet", "-vettool="+os.Args[2], "./...")
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	for _, m := range marks {
		if want := fmt.Sprintf("%s:%d:", filepath.Base(m.file), m.line); err != nil && strings.Contains(string(out), want) && strings.Contains(string(out), " go1.21, where") {
			pass(ruleOf(m.file), "lint")
		} else {
			fail(ruleOf(m.file), "%s:%d: %s did not report it: %s", filepath.ToSlash(m.file), m.line, m.want, short(string(out)))
		}
	}
}

var analysed = []string{"./cases/...", "./held/...", "./heldtest/..."}

func golangci() (got []finding) {
	report := filepath.Join(os.TempDir(), fmt.Sprintf("relearn-go-%d.json", os.Getpid()))
	defer func() { _ = os.Remove(report) }()
	out, _ := run(os.Args[1], append([]string{"run", "--allow-parallel-runners", "--output.json.path=" + report, "--output.text.path=stderr"}, analysed...)...)
	b, err := os.ReadFile(report)
	if err != nil {
		check(fmt.Errorf("golangci-lint gave no report: %s", out))
	}
	var lint struct {
		Issues []struct {
			FromLinter, Text string
			Pos              struct {
				Filename string
				Line     int
			}
		}
	}
	check(json.Unmarshal(b, &lint))
	for _, i := range lint.Issues {
		if i.FromLinter == "typecheck" {
			check(fmt.Errorf("the cases do not compile: %s", i.Text))
		}
		got = append(got, finding{i.FromLinter, rel(i.Pos.Filename), i.Text, i.Pos.Line})
	}
	return got
}

func relearnvet() (got []finding) {
	cmd := exec.Command("go", append([]string{"vet", "-vettool=" + os.Args[2], "-json"}, analysed...)...)
	cmd.Stderr = os.Stderr
	own, err := cmd.Output()
	if err != nil {
		check(fmt.Errorf("relearnvet: %w", err))
	}
	d := json.NewDecoder(bytes.NewReader(own))
	for d.More() {
		var pkgs map[string]map[string][]struct{ Posn, Message string }
		check(d.Decode(&pkgs))
		for _, checks := range pkgs {
			for name, fs := range checks {
				for _, f := range fs {
					at := position.FindStringSubmatch(f.Posn)
					line := 0
					_, err := fmt.Sscan(at[2], &line)
					check(err)
					got = append(got, finding{name, rel(at[1]), f.Message, line})
				}
			}
		}
	}
	return got
}

func lints(marks []mark) {
	got := append(golangci(), relearnvet()...)
	for _, m := range marks {
		if m.kind != "lint" {
			continue
		}
		name, code, _ := strings.Cut(m.want, "/")
		if slices.ContainsFunc(got, func(f finding) bool {
			return f.check == name && f.file == m.file && f.line == m.line && strings.HasPrefix(f.text, code)
		}) {
			pass(ruleOf(m.file), "lint")
		} else {
			fail(ruleOf(m.file), "%s:%d: %s did not report it", filepath.ToSlash(m.file), m.line, m.want)
		}
	}
	for _, f := range got {
		if !strings.HasPrefix(filepath.Base(f.file), "hit") && !strings.HasSuffix(f.file, "_test.go") {
			fail(ruleOf(f.file), "%s:%d must be silent, and %s says: %s", filepath.ToSlash(f.file), f.line, f.check, f.text)
		}
	}
}

func compiles(marks []mark) {
	outs := map[string]string{}
	for _, m := range marks {
		if m.kind != "compile" {
			continue
		}
		dir := "./" + filepath.ToSlash(filepath.Dir(m.file))
		if _, ok := outs[dir]; !ok {
			out, err := run("go", "build", "-gcflags=-e", "-tags=hittype", dir)
			if err == nil {
				out = "it compiled"
			}
			outs[dir] = filepath.ToSlash(out)
		}
		at := fmt.Sprintf("%s:%d:", filepath.Base(m.file), m.line)
		if slices.ContainsFunc(strings.Split(outs[dir], "\n"), func(l string) bool { return strings.Contains(l, at) && strings.Contains(l, m.want) }) {
			pass(ruleOf(m.file), "compile")
		} else {
			fail(ruleOf(m.file), "%s:%d: no compile error %q in: %s", filepath.ToSlash(m.file), m.line, m.want, strings.TrimSpace(outs[dir]))
		}
	}
}

func tests(tags []string, marks []mark) {
	for _, t := range tags {
		tag := filepath.Base(t)
		b, err := os.ReadFile(filepath.Join(t, "case_test.go"))
		if errors.Is(err, os.ErrNotExist) {
			continue
		}
		check(err)
		exe, err := filepath.Abs(filepath.Join(t, "race.test.exe"))
		check(err)
		if out, err := run("go", "test", "-race", "-vet=off", "-c", "-o", exe, "./"+filepath.ToSlash(t)); err != nil {
			fail(tag, "the test does not compile: %s", short(out))
			continue
		}
		for _, f := range testName.FindAllStringSubmatch(string(b), -1) {
			name := f[1]
			out, err := "", error(nil)
			if strings.HasPrefix(name, "Fuzz") { // the fuzzer needs a build of its own
				out, err = run("go", "test", "-vet=off", "-run=^"+name+"$", "-fuzz=^"+name+"$", "-fuzztime=10s", "./"+filepath.ToSlash(t))
			} else {
				out, err = run(exe, "-test.count=1", "-test.timeout=60s", "-test.run=^"+name+"$")
			}
			if f[2] == "Clean" {
				if err != nil {
					fail(tag, "%s must pass: %s", name, short(out))
				} else {
					pass(tag, "clean")
				}
				continue
			}
			i := slices.IndexFunc(marks, func(m mark) bool { return m.name == name && ruleOf(m.file) == tag })
			switch {
			case i < 0:
				fail(tag, "%s names no reason to fail", name)
			case err == nil:
				fail(tag, "%s must fail, and it passed", name)
			case !strings.Contains(out, marks[i].want):
				fail(tag, "%s failed for another reason than %q: %s", name, marks[i].want, short(out))
			default:
				pass(tag, "test")
			}
		}
		check(os.RemoveAll(filepath.Join(t, "testdata"))) // what the fuzzer found is the expected finding
	}
}

func short(s string) string { return s[:min(len(s), 600)] }

// table holds controls.tsv to the cases: each rule has a row, and each lint row was seen to report.
func table(tags []string, marks []mark) {
	b, err := os.ReadFile("controls.tsv")
	check(err)
	rules, lintRows := map[string]bool{}, map[string]bool{}
	for n, l := range strings.Split(strings.TrimSpace(string(b)), "\n")[1:] {
		c := strings.Split(l, "\t")
		if len(c) != 6 || c[4] != "WHOLE" && c[4] != "PART" || (c[4] == "WHOLE") != (c[5] == "-") {
			fail("held", "controls.tsv row %d is not in shape", n+2)
			continue
		}
		rules[c[0]] = true
		if _, err := os.Stat(c[3]); err != nil {
			fail(c[0], "controls.tsv names %s, which is not there", c[3])
		}
		if c[1] == "lint" {
			id := strings.TrimPrefix(c[2], "relearnvet/")
			lintRows[c[0]+" "+id] = true
			if !slices.ContainsFunc(marks, func(m mark) bool { return m.kind == "lint" && m.want == id && ruleOf(m.file) == c[0] }) {
				fail(c[0], "controls.tsv names %s and no hit case shows it", id)
			}
		}
	}
	for _, m := range marks {
		if key := ruleOf(m.file) + " " + m.want; m.kind == "lint" && !lintRows[key] {
			lintRows[key] = true
			fail(ruleOf(m.file), "%s reports a hit and controls.tsv has no row for it", m.want)
		}
	}
	for _, t := range tags {
		if !rules[filepath.Base(t)] {
			fail(filepath.Base(t), "no row in controls.tsv")
		}
	}
}
