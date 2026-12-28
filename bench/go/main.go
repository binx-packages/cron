// As bench/speed.bx, with github.com/robfig/cron.
package main

import (
	"fmt"
	"time"

	"github.com/robfig/cron/v3"
)

func main() {
	montreal, err := time.LoadLocation("America/Montreal")
	if err != nil {
		panic(err)
	}
	for _, text := range []string{"*/5 * * * *", "30 2 * * 1-5", "0 0 1 1,7 *", "0 0 29 2 *"} {
		rule, err := cron.ParseStandard(text)
		if err != nil {
			panic(err)
		}
		start := time.Unix(1798779600, 0).In(montreal)
		best, sum := int64(1)<<60, int64(0)
		for round := 0; round < 7; round++ {
			began := time.Now()
			at := start
			sum = 0
			for i := 0; i < 20000; i++ {
				// It gives nothing for more than five years ahead.
				if next := rule.Next(at); !next.IsZero() {
					at = next
				}
				if i%50 == 49 {
					sum += at.Unix()
					at = start
				}
			}
			best = min(best, time.Since(began).Nanoseconds())
		}
		fmt.Printf("next of %s\t%d\t%d\n", text, best/20000, sum)
	}
	best, sum := int64(1)<<60, 0
	for round := 0; round < 7; round++ {
		began := time.Now()
		sum = 0
		for i := 0; i < 5000; i++ {
			if _, err := cron.ParseStandard("*/10 9-17 1,15 jan-jun mon-fri"); err == nil {
				sum++
			}
		}
		best = min(best, time.Since(began).Nanoseconds())
	}
	fmt.Printf("reading a rule\t%d\t%d\n", best/5000, sum)
}
