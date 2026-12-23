package cases

type HitState int

const (
	HitPending HitState = iota // hit: enumzero
	HitActive
	HitClosed
)

func HitName(s HitState) string {
	switch s { // hit: exhaustive
	case HitPending:
		return "p"
	default:
		return "?"
	}
}

func HitFrom(n int) HitState { return HitState(n) } // hit: enumconv

func HitConstant() HitState { return 42 } // hit: enumconv

type HitWire struct {
	S HitState `json:"s"` // hit: enumdecode
}

func HitArea(s Shape) int {
	switch s := s.(type) { // hit: gochecksumtype
	case Circle:
		return 3 * s.R * s.R
	}
	return 0
}
