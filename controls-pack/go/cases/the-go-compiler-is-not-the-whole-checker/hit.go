package cases

import (
	"fmt"
	"os"
	"sync"
)

// go build accepts every line of this file.

func HitIgnored() { os.Remove("x") } // hit: errcheck

func HitVerb() { fmt.Printf("%d\n", "three") } // hit: govet/printf

func HitLock(mu sync.Mutex) { mu.Lock() } // hit: govet/copylocks
