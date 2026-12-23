//go:build hittype

package cases

func hitReader(in <-chan int) {
	close(in) // hit: compile cannot close receive-only channel in
	in <- 1   // hit: compile cannot send to receive-only channel <-chan int in
}
