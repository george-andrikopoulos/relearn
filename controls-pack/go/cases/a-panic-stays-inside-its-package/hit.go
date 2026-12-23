package cases

import (
	"fmt"
	"regexp"
)

func HitParse(n int) int {
	if n < 0 {
		panic("negative") // hit: forbidigo
	}
	return n
}

func HitAssert(v any) string { return v.(string) } // hit: forcetypeassert

func HitPattern(p string) *regexp.Regexp { return regexp.MustCompile(p) } // hit: mustdynamic

func HitSwallow(f func()) {
	defer func() {
		if r := recover(); r != nil { // hit: recoverdrop
			fmt.Println("something went wrong")
		}
	}()
	f()
}

func HitOther(f func()) {
	defer func() { fmt.Println(recover()) }()
	go f() // hit: rawgo
}
