//go:build hittype

package cases

func hitCall(step int64, c Config) {
	Wait(step)      // hit: compile cannot use step (variable of type int64)
	Wait(c.Timeout) // hit: compile cannot use c.Timeout
}
