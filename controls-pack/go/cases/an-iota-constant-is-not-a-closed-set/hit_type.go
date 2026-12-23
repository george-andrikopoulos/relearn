//go:build hittype

package cases

var _ = Shape(42) // hit: compile cannot convert 42 (untyped int constant) to type Shape
