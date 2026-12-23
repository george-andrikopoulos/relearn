package copies

type item struct {
	n    int
	next *item
}

func lost(items []item) {
	for _, v := range items {
		v.n++ // want `v is a copy`
	}
	for _, v := range items {
		v.n = 1 // want `v is a copy`
	}
}

func kept(items []item, ptrs []*item) (out []item) {
	for i := range items {
		items[i].n++
	}
	for _, p := range ptrs {
		p.n++
	}
	for _, v := range items {
		v.n++
		out = append(out, v)
	}
	return out
}
