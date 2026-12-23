package closes

type c struct{}

func (c) close(int) {}

func f(ch chan int, x c) {
	x.close(1)
	close(ch) // want `a second close panics`
}
