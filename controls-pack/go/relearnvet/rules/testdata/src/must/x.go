package must

import "regexp"

var ok = regexp.MustCompile(`^a+$`)

func dynamic(pattern string) bool { return regexp.MustCompile(pattern).MatchString("a") } // want `only known at run time`

func constant() bool { return regexp.MustCompile("^b$").MatchString("b") }

func MustParse(s string) *regexp.Regexp { return regexp.MustCompile(s) }
