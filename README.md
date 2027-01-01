# cron

Work at certain hours, for [BinX](https://binx-lang.org): the rules of cron (`30 2 * * 1-5`), when they come next, and a scheduler that runs your functions. It runs inside your program: no line in the server's crontab.

```binx
import cron
import time

fn clean(run: cron.Run) -> ! {
  print("cleaning, for {run.at.iso()}")
}

fn main() -> ! {
  let montreal = time.zone("America/Montreal")

  let rule = cron.rule("30 2 * * 1-5")
  print(rule.describe())                        // At 02:30, from Monday to Friday
  for t in rule.upcoming(montreal.now_in(), 3) {
    print(t.iso())                              // 2027-01-04T02:30:00-05:00, and two more
  }

  let s = cron.start_with([cron.job("clean", "30 2 * * 1-5", clean)?], cron.Options(zone: montreal))?
  s.stop(5000)                                  // a server says: s.run_until_stopped(30_000)
}
```

- **Every rule you know**: 5 parts, 6 with seconds, 7 with years, names, `L`, `W`, `#`, `@daily`, `@every 90s`.
- **Time zones done right**: [what happens at 02:30](#when-the-clocks-change) on the night without a 02:30 is written down, tested, and yours to choose.
- **The next moment, the one before, and the rule in words.**
- **A scheduler** where each run is a process: a crash stays there. You choose what happens when [a run takes too long](#a-run-that-is-still-going) or [was lost](#runs-that-were-lost), and it [stops cleanly](#stopping).
- **Fast**: the next moment takes 0.2 to 0.4 microseconds, [4 to 280 times less than in Go](#speed).
- **No permission**: no files, no network.

## Installing

```sh
binx add github.com/binx-packages/cron
```

## Contents

- [cron or queue?](#cron-or-queue)
- [Rules](#rules)
- [Asking a rule](#asking-a-rule)
- [When the clocks change](#when-the-clocks-change)
- [Running work](#running-work)
- [A run that is still going](#a-run-that-is-still-going)
- [Runs that were lost](#runs-that-were-lost)
- [What happened](#what-happened)
- [Stopping](#stopping)
- [Compared with other libraries](#compared-with-other-libraries)
- [Speed](#speed)
- [Limits](#limits)
- [Tests](#tests)

## cron or queue?

The [`queue`](https://github.com/binx-packages/queue) package has schedules too: `worker.every("30 2 * * *", job)`. They do different things, and work together.

| | `cron` | `queue` |
|---|---|---|
| Needs | Nothing | A database or Redis |
| Runs | A function of this program | A job in a table, by any worker |
| With three servers | Each one runs it | One of them does |
| When it fails | You're told | It's tried again |
| When the program stops halfway | The run is gone | Another worker does it again |
| Rules | All of this page | 5 parts, with numbers, `*`, `,`, `-` and `/` |

Use `cron` for what belongs to one program: emptying a cache, reading prices again, closing what nobody uses. Use `queue` for what must happen once and for sure: invoices, mails. A rule in `cron` can also push a job to a queue, and then `L`, `#` or seconds work there as well.

## Rules

```
┌──────────── second, 0-59 (may be left out: 0)
│  ┌───────── minute, 0-59
│  │ ┌─────── hour, 0-23
│  │ │ ┌───── day of the month, 1-31
│  │ │ │ ┌─── month, 1-12 or JAN-DEC
│  │ │ │ │ ┌─ weekday, 0-7 or SUN-SAT (0 and 7 are Sunday)
│  │ │ │ │ │ ┌ year, 1970-2199 (may be left out: every year)
0 30 2 * * 1 *
```

A rule has 5 parts, 6 with the seconds first, or 7 with the year last. Big and small letters are the same.

| In a part | Means |
|---|---|
| `*` | Every value. In the days also `?` |
| `5`, `mon`, `jan` | This one |
| `1,15` | These |
| `9-17`, `mon-fri` | From, to. Weekdays go round: `fri-mon` |
| `*/10` | Every 10, from the lowest one |
| `9-17/2`, `5/15` | Every 2 from 9 to 17; every 15 from 5 on |

| Only for the day of the month | |
|---|---|
| `L`, `L-3` | The last day, the third one before it |
| `15W` | The working day (Monday to Friday) nearest to the 15th, in the same month |
| `LW` | The last working day |

| Only for the weekday | |
|---|---|
| `fri#2`, `5#2` | The second Friday of the month, up to `#5` |
| `friL`, `5L`, `fri#L` | The last Friday of the month |

| Whole rules | |
|---|---|
| `@yearly`, `@annually` | `0 0 1 1 *` |
| `@monthly` | `0 0 1 * *` |
| `@weekly` | `0 0 * * 0` |
| `@daily`, `@midnight` | `0 0 * * *` |
| `@hourly` | `0 * * * *` |
| `@every 90s` | So long after the one before: `90s`, `5m`, `1h30m`, `2d` |

`CRON_TZ=America/Montreal 0 9 * * *` says its time zone in front. `TZ=` does the same.

**A day and a weekday**, `0 0 13 * fri`, mean the 13th **or** a Friday, as in every cron. With the setting `both_days` they mean Friday the 13th.

What can't be read says why, and nothing is guessed:

```binx
match cron.rule("0 25 * * *") {
  ok(_) -> {}
  err(e) -> print(e.message)      // cron: the hour "25" isn't 0 to 23
}
```

## Asking a rule

```binx
let rule = cron.rule("0 18 LW * *")
let start = time.parse("2027-01-01T12:00:00-05:00")

match rule.next(start) {
  some(t) -> print(t.iso())             // 2027-01-29T18:00:00-05:00
  none -> print("never again")
}
print(rule.describe())                  // At 18:00, on the last working day of the month
print(rule.matches(start))              // false
```

| `cron.` | |
|---|---|
| `rule(text)` | Reads a rule |
| `rule_with(text, settings)` | With a `cron.Settings`, below |

| A `cron.Rule` | |
|---|---|
| `next(at)`, `previous(at)` | The first moment after `at`, the last one before it. `none` when there is none: `0 0 31 2 *` |
| `upcoming(at, count)` | The next `count` moments |
| `between(from, to, most)` | The moments after `from` up to `to`, `most` at most |
| `matches(at)` | Whether it happens in this second |
| `describe()` | In English |
| `to_text()` | As you wrote it |
| `every_seconds()` | The seconds of an `@every`, 0 for others |
| `zone()` | The zone it has, if any |

| `cron.Settings` | |
|---|---|
| `zone` | Whose clocks the rule means. `none`, the default: those of the time you ask about |
| `skipped` | When the clocks jump over it: `cron.Soon` (the default) or `cron.LeftOut` |
| `repeated` | When the clocks show it twice: `cron.First` (the default) or `cron.Twice` |
| `both_days` | A day and a weekday must both be right. `false` |

## When the clocks change

In Montreal, on the 14th of March 2027, the clocks go from 01:59:59 to 03:00:00. On the 7th of November they go from 01:59:59 back to 01:00:00.

| Rule | In March | In November |
|---|---|---|
| `30 2 * * *`, a time that isn't there | Runs at 03:00, at once when the clocks have jumped. With `cron.LeftOut`: not that night | Runs once |
| `30 1 * * *`, a time that is there twice | Runs once | Runs the first time. With `cron.Twice`: both times |
| `*/30 * * * *`, how often | 01:30, 03:00, 03:30: nothing is added | Goes on through both hours |

So a backup of every night runs once every night. A rule with a `*` in its seconds, minutes or hours says how often, and goes on by the real time; the two settings are for the others.

```binx
let montreal = time.zone("America/Montreal")
let before = montreal.date_time_in(2027, 3, 13, 12, 0, 0)
for t in cron.rule("30 2 * * *")?.upcoming(before, 2) {
  print(t.iso())            // 2027-03-14T03:00:00-04:00, 2027-03-15T02:30:00-04:00
}
```

Several times of a rule in the missing hour, as in `0,20,40 2 * * *`, become one run at 03:00.

## Running work

A job is a name, a rule and a function that gets the run. Each run is a process of its own.

```binx
import cron
import time

fn read_prices(run: cron.Run) -> ! {
  print("prices of {run.at.iso()}")
}

fn main() -> ! {
  var prices = cron.job("prices", "*/10 8-18 * * mon-fri", read_prices)
  prices.at_start = true          // also right now
  prices.limit = 60_000           // stopped after a minute
  prices.busy = cron.StopOther

  let s = cron.start_with([prices], cron.Options(zone: time.zone("America/Montreal")))
  s.stop(1000)
}
```

| `cron.` | |
|---|---|
| `job(name, rule, work)` | A `cron.Job`; `work` is a `fn(cron.Run) -> !` |
| `start(jobs)` | A `cron.Scheduler`, running. Rules without a zone mean UTC |
| `start_with(jobs, options)` | With `cron.Options(zone: ..., tell: ...)`: whose clocks, and [who hears what happened](#what-happened) |

| A `cron.Job` | |
|---|---|
| `name`, `rule`, `work` | As given. For a rule with settings: `j.rule = cron.rule_with(...)` |
| `busy` | [When the run before is still going](#a-run-that-is-still-going): `cron.LeaveOut` |
| `lost`, `last` | [What to do about lost runs](#runs-that-were-lost): `cron.Once`, `none` |
| `limit` | Milliseconds that a run may take. 0: no limit |
| `at_start` | Also runs when the scheduler gets it. `false` |

| A `cron.Run` | |
|---|---|
| `job` | The name |
| `at` | The moment it's for. Use it for a date in a report: `time.now()` may be a day later |
| `lost` | How many earlier moments it stands for, up to 1000 |

| A `cron.Scheduler` | |
|---|---|
| `add(job)`, `remove(name)` | While it runs. A name can be there once |
| `run_now(name)` | A run right now |
| `pause(name)`, `resume(name)` | The moments in between are not made up for |
| `jobs()` | A `cron.Status` for each: `name`, `rule`, `next`, `last`, `going`, `waiting`, `paused`, `runs`, `problems` |
| `stop(ms)`, `run_until_stopped(ms)` | [Below](#stopping) |

## A run that is still going

It's 10:10 and the run of 10:00 hasn't ended. `busy` says what to do:

| | |
|---|---|
| `cron.LeaveOut` | No run at 10:10. The default |
| `cron.Wait` | The run of 10:10 begins when the other one ends. Up to 1000 wait |
| `cron.Together` | Both. Nothing limits how many |
| `cron.StopOther` | The run of 10:00 is stopped, and that of 10:10 begins |

A run that is stopped ends where it is, and what it holds is freed. Processes that it started itself go on, unless it [linked](https://binx-lang.org/docs/concurrency) them.

## Runs that were lost

A laptop sleeps, a server restarts, a machine has no time. Then some moments have passed when the scheduler looks again. `lost` says what to do:

| | |
|---|---|
| `cron.Once` | One run for all of them. `run.at` is the last moment, and `run.lost` counts the others. The default |
| `cron.Forget` | None, unless the last one is less than a minute late |
| `cron.Each` | One for each, of more than 1000 the last 1000. For more than one to run, `busy` must be `cron.Wait` or `cron.Together` |

The scheduler keeps nothing on a disk. For what was lost while the program was off, tell it when the job ran last:

```binx
import cron
import fs
import time

fn bill(run: cron.Run) -> ! {
  print("bills of {run.at.iso()}, and of {run.lost} days before")
  fs.write("/tmp/bill.last", run.at.iso())
}

fn main() -> ! {
  var bills = cron.job("bills", "0 4 * * *", bill)
  if fs.exists("/tmp/bill.last") {
    bills.last = time.parse(fs.read("/tmp/bill.last")?)
  }
  cron.start([bills])?.stop(1000)
}
```

A clock that is set back doesn't make a moment run twice, unless by more than 3 hours: then the clock was wrong, and all jobs begin anew.

## What happened

Without anything else, problems go to the error output, a line for each. To send them elsewhere, or to hear of everything, give `tell` a function:

```binx
let s = cron.start_with([cron.job("clean", "@daily", fn(run) => Invalid("the disk is full"))?], cron.Options(
  tell: fn(e) {
    if e.is_problem() {
      print(e.to_text())      // clean of 2027-01-04T14:30:12Z failed: the disk is full
    }
  }
))?
s.run_now("clean")
s.stop(1000)
```

A `cron.Event` has the name of the `job`, the moment `at`, the `ms` it took and `what`:

| `cron.What` | |
|---|---|
| `Began`, `Done` | |
| `Failed(message)` | The function gave an error |
| `Crashed(message)` | It panicked; the message has the file and the line |
| `Stopped(reason)` | By `limit`, by `StopOther` or by the end of the scheduler |
| `Overlapped` | Left out, because the one before was still going |
| `Missed(runs)` | So many moments have no run |

The function is called for one event after the other. If it's slow, the runs don't wait for it, and beyond 1000 events that wait, new ones are dropped.

## Stopping

```
s.run_until_stopped(30_000)
```

At the end of `main`, this waits for Ctrl+C or for what Docker, Kubernetes and systemd send to stop a program. From then on nothing begins, and what is going has 30 seconds to end. The rest is stopped, and you get the names of those jobs. `s.stop(ms)` does it without waiting for a signal. A scheduler that has stopped leaves no process behind, so a program can start and stop as many as it likes.

## Compared with other libraries

Go's is [robfig/cron](https://github.com/robfig/cron) 3.0.1; Rust's are [croner](https://crates.io/crates/croner) 3 and [cron](https://crates.io/crates/cron) 0.15. Each answer comes from a program that tried it.

| | cron | Go | Rust, croner | Rust, cron |
|---|---|---|---|---|
| 5 parts; 6 with seconds | yes; yes | yes; as a setting | yes; as a setting | no; yes |
| Years | yes | no | yes | yes |
| Names, `@daily` | yes | yes | yes | yes |
| Sunday is | 0 and 7 | 0 | 0 and 7 | 1 |
| `fri-mon` | yes | no | no | no |
| `L`, `15W`, `fri#2` | yes | no | yes | no |
| `LW`, `L-3` | yes | no | no | no |
| `@every 5m`, `CRON_TZ=` | yes | yes | no | no |
| A day and a weekday | either, or both | either | either, or both | both |
| 02:30 on the night without it | 03:00, or left out | left out | 03:00 | left out |
| 01:30 on the night with two | once, or twice | twice | once | twice |
| The moment before | yes | no | yes | yes |
| In words | English | no | English and others | no |
| A scheduler | yes | yes | no | no |
| A run that is still going | 4 ways | 3 ways | | |
| Lost runs | 3 ways | one run | | |
| A limit for a run | yes | no | | |

In Rust, a scheduler is another crate, such as tokio-cron-scheduler.

If you come from Laravel:

| Laravel | Here |
|---|---|
| `Schedule::call($f)->dailyAt('02:30')` | `cron.job("name", "30 2 * * *", f)` |
| `->timezone('America/Montreal')` | `cron.Options(zone: ...)`, or `CRON_TZ=` in the rule |
| `->withoutOverlapping()` | The default |
| `->onOneServer()` | [`queue`](#cron-or-queue) |
| `->onFailure(...)` | `tell` |
| `schedule:run` in the crontab | `s.run_until_stopped(30_000)` |

## Speed

| Nanoseconds | cron | cron (tuned) | Go | Rust, croner | Rust, cron |
|---|---|---|---|---|---|
| Next moment of `*/5 * * * *` | 190 | 184 | 687 | 416 | 181 |
| Next moment of `30 2 * * 1-5` | 173 | 172 | 1534 | 889 | 239 |
| Next moment of `0 0 1 1,7 *` | 316 | 322 | 27679 | 4487 | 184 |
| Next moment of `0 0 29 2 *` | 410 | 404 | 114048 | 24593 | 212 |
| Reading `*/10 9-17 1,15 jan-jun mon-fri` | 1473 | 1467 | 740 | 14351 | 2083 |

`bench/run.sh` measured this on an Apple M-series laptop with 8 cores: nanoseconds for one answer, in Montreal's time, the best of 21 rounds. Other programs were running (a load of 45), so expect a tenth more or less. "Tuned" is `binx build --unchecked`.

- **Finding a moment** goes from one month that fits to the next, and from one bit to the next; Go tries hour after hour and day after day.
- **Rust's `cron` crate** is about as fast for daily rules, and up to twice as fast for rare dates. Here most of that time goes to the clock changes: the package asks for the offset a day before and a day after each moment, to do the right thing on those two nights.
- **Reading a rule** takes twice the time of Go, and less than in both Rust crates. Read it once and keep it.

## Limits

- **Nothing is on a disk**, and each program runs its own jobs. For work that must survive the program, or happen on one of many servers, there is [`queue`](#cron-or-queue).
- **English only** for `describe`.
- **`H`** (Jenkins) and **`@reboot`** aren't there. For the second: `at_start`.
- **Years from 1970 to 2199** in the part for years. Without that part, rules work before and after too.
- **`*/40` isn't every 40 minutes**, here as in every cron: it's at 0 and 40 of each hour. `@every 40m` is.
- **`@every` counts from the start** of the scheduler, or from `last`.
- **A scheduler looks at the clock every 30 seconds** at least, so a clock that somebody sets, or a computer that wakes up, is noticed within that time.

## Tests

`./test.sh` runs the tests and requires every line of the package to run. Some of what they do:

- **Go**: 4,000 random rules, and the 5 moments that robfig/cron finds for each. All are the same.
- **Rust**: 6,000 more with `L`, `W`, `#` and years, forwards and backwards, against croner. They are the same but for 46 cases in the days when clocks change, where croner sometimes skips a run or adds one.
- **A slow judge** for those days: it looks at every minute of a day and a half in Montreal, St. John's, Paris, Beirut, Havana, Tokyo and on Lord Howe Island, whose clocks change by half an hour. 520 random rules must find the same moments, in both directions.
- **3,000 random texts**, which must give a rule or an error.

`tools/make.sh` makes the files again.

## License

[Apache License, Version 2.0](LICENSE). [NOTICE](NOTICE) names what was made with the work of others.
