package trims

import "strings"

func f(s string) {
	strings.TrimLeft(s, "www.")   // want "each letter"
	strings.TrimRight(s, ".json") // want "each letter"
	strings.Trim(s, "0x")         // want "each letter"
	strings.Trim(s, " \t\n")
	strings.Trim(s, "/")
	strings.TrimLeft(s, "vV")
	strings.TrimRight(s, "0123456789")
	strings.TrimLeft(s, "abcdefghijklmnopqrstuvwxyz")
	strings.TrimPrefix(s, "www.")
}
