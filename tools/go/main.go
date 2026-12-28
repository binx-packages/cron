// Moments of random rules, as github.com/robfig/cron gives them, one line of
// JSON each. Its parts are the plain ones: no L, W or #.
package main

import (
	"encoding/json"
	"math/rand"
	"os"
	"strconv"
	"strings"
	"time"

	"github.com/robfig/cron/v3"
)

type Case struct {
	Rule string  `json:"rule"`
	Zone string  `json:"zone"`
	From int64   `json:"from"`
	Next []int64 `json:"next"`
}

var random = rand.New(rand.NewSource(20270101))

func value(low, high int, names []string) string {
	n := low + random.Intn(high-low+1)
	if len(names) > 0 && random.Intn(3) == 0 {
		return names[n-low]
	}
	return strconv.Itoa(n)
}

func field(low, high int, names []string, any int) string {
	if random.Intn(100) < any {
		return "*"
	}
	var items []string
	for i := 0; i < 1+random.Intn(3); i++ {
		switch random.Intn(5) {
		case 0:
			a := low + random.Intn(high-low+1)
			b := a + random.Intn(high-a+1)
			items = append(items, strconv.Itoa(a)+"-"+strconv.Itoa(b))
		case 1:
			items = append(items, "*/"+strconv.Itoa(1+random.Intn(high/2)))
		case 2:
			a := low + random.Intn(high-low+1)
			items = append(items, strconv.Itoa(a)+"/"+strconv.Itoa(1+random.Intn(high/2)))
		default:
			items = append(items, value(low, high, names))
		}
	}
	return strings.Join(items, ",")
}

func main() {
	months := strings.Split("jan feb mar apr may jun jul aug sep oct nov dec", " ")
	days := strings.Split("SUN MON TUE WED THU FRI SAT", " ")
	zones := []string{"UTC", "Asia/Kolkata", "Asia/Tokyo"}
	parser := cron.NewParser(cron.SecondOptional | cron.Minute | cron.Hour | cron.Dom | cron.Month | cron.Dow | cron.Descriptor)
	out := json.NewEncoder(os.Stdout)
	names := []string{"@yearly", "@monthly", "@weekly", "@daily", "@hourly", "@every 90m"}
	for i := 0; i < 4000; i++ {
		rule := field(0, 59, nil, 30) + " " + field(0, 23, nil, 40) + " " + field(1, 31, nil, 60) + " " + field(1, 12, months, 60) + " " + field(0, 6, days, 60)
		if i%2 == 0 {
			rule = field(0, 59, nil, 20) + " " + rule
		}
		if i < len(names) {
			rule = names[i]
		}
		zone, err := time.LoadLocation(zones[i%len(zones)])
		if err != nil {
			panic(err)
		}
		schedule, err := parser.Parse(rule)
		if err != nil {
			panic(rule + ": " + err.Error())
		}
		at := time.Unix(1735689600+random.Int63n(20*365*86400), 0).In(zone)
		c := Case{rule, zone.String(), at.Unix(), []int64{}}
		for n := 0; n < 5; n++ {
			at = schedule.Next(at)
			if at.IsZero() {
				break
			}
			c.Next = append(c.Next, at.Unix())
		}
		out.Encode(c)
	}
}
