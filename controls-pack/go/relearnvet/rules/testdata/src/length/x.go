package length

func bad(b []byte, n uint32, m uint64) bool {
	return len(b) < int(m) || // want `int\(m\) can wrap`
		uint32(len(b)) < 8+n || // want `8 \+ n can wrap`
		len(b)-4 > 0
}

func good(b []byte, n uint16, i int, m uint64) bool {
	return len(b) >= 8 && m <= uint64(len(b)-8) && len(b) > int(n) && len(b) > i+4
}
