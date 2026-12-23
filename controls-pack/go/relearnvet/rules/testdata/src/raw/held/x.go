package held

func f(c chan int) { go f(c); close(c) }
