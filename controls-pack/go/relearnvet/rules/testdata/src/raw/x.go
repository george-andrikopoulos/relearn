package raw

func f() { go f() } // want `nothing waits for this goroutine`
