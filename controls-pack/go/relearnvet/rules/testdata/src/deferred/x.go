package deferred

import "fmt"

type job struct{ n int }

func bad() (err error) {
	count := 0
	defer fmt.Println(count) // want `count is read now, and line 12 changes it`
	defer note("job", err)   // want `err is read now, and line 13 changes it`
	j := &job{}
	count++
	err = fmt.Errorf("x")
	defer fmt.Println(j.n) // want `j.n is read now, and line 15 changes it`
	j.n = 4
	return err
}

func note(string, error) {}

func good(j *job) {
	count := 0
	defer func() { fmt.Println(count) }()
	count++
	name := "a"
	defer fmt.Println(name, j)
	defer func(old int) { count = old }(count)
	count++
}
