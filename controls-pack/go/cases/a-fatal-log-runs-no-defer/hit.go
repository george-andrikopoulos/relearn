package cases

import (
	"log"
	"os"
)

func HitRun() {
	dir, err := os.MkdirTemp("", "job")
	if err != nil {
		log.Fatal(err) // hit: revive/deep-exit
	}
	defer func() { log.Print(os.RemoveAll(dir)) }()
	if err := os.Chdir(dir); err != nil {
		log.Fatalf("change to %s: %v", dir, err) // hit: revive/deep-exit gocritic/exitAfterDefer
	}
}

func HitExit() { os.Exit(1) } // hit: revive/deep-exit
