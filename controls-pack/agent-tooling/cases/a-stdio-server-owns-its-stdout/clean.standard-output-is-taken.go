// not: standard-output-is-taken
package main
func main() { fmt.Fprintln(os.Stderr, "Server started") }
