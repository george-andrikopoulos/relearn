package states

type Bad int

const (
	Pending Bad = iota // want `a forgotten Bad is silently Pending`
	Active
)

type Good int

const (
	GoodUnknown Good = iota
	GoodPending
)

type FromOne int

const (
	One FromOne = iota + 1
	Two
)

type Flag int

const (
	A Flag = 1 << iota
	B
	C
	D
)
