//go:build hittype

package cases

func hitDirect(c Counter) {
	c.m.v["a"]++ // hit: compile c.m.v undefined
}
