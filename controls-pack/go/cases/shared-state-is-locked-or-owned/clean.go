package cases

import "example.com/controls/held"

type Counter struct{ m *held.Guarded[map[string]int] }

func NewCounter() Counter { return Counter{held.Guard(map[string]int{})} }

func (c Counter) Add(k string) { c.m.With(func(m *map[string]int) { (*m)[k]++ }) }

func (c Counter) Get(k string) int {
	return held.From(c.m, func(m *map[string]int) int { return (*m)[k] })
}
