// Command relearnvet holds the Go rules that no published linter holds.
//
//	go vet -vettool=$(which relearnvet) ./...     facts from dependencies, cached
//	relearnvet ./...                              the same analyzers in one process
//	relearnvet -rawgo=false -rawclose=false ./... for a project that has not adopted the held package
//
// A finding that is right as it stands takes a comment on its line or on the line above:
//
//	//relearn:allow <analyzer> <reason>
//
// A comment without a reason suppresses nothing.
package main

import (
	"golang.org/x/tools/go/analysis/multichecker"

	"relearnvet/rules"
)

func main() { multichecker.Main(rules.All()...) }
