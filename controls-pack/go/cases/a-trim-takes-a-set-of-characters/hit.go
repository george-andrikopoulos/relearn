package cases

import "strings"

func HitPrefix(s string) string { return strings.TrimLeft(s, "www.") } // hit: trimset staticcheck/SA1024

func HitSuffix(s string) string { return strings.TrimRight(s, ".json") } // hit: trimset
