package cases

import "strings"

func Prefix(s string) string { return strings.TrimPrefix(s, "www.") }

func Suffix(s string) string { return strings.TrimSuffix(s, ".json") }

func Slashes(s string) string { return strings.Trim(s, "/ ") }
