package shares

import "slices"

var defaults = []string{"a"}

type config struct{ args []string }

func (c *config) command(x string) []string {
	return append(c.args, x) // want `spare capacity of c.args`
}

func (c *config) local(x string) int {
	all := append(c.args, x)    // want `spare capacity of c.args`
	some := append(defaults, x) // want `spare capacity of defaults`
	return len(all) + len(some)
}

func (c *config) add(x string) { c.args = append(c.args, x) }

func (c *config) remove(i int) { c.args = append(c.args[:i], c.args[i+1:]...) }

func (c *config) clean(x string) []string {
	_ = append(c.args[:len(c.args):len(c.args)], x)
	return slices.Concat(c.args, []string{x})
}

func AppendTo(dst []byte, b byte) []byte { return append(dst, b) }
