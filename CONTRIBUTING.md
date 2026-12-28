# Contributing to cron

Thanks for helping! cron is BinX's package for work at certain hours.

## Reporting a problem or an idea

Questions and open-ended ideas go to the [discussions board](https://github.com/orgs/binx-lang/discussions), shared by every BinX repository. For a bug or a concrete change, use the issue forms: they ask for what's needed to act on it (the rule, the time zone, the moment you asked from, what you expected, `binx --version`). Search the issues first; it may already be there. A security problem (a rule that crashes or hangs a program) goes to GitHub's private [Report a vulnerability](https://github.com/binx-packages/cron/security/advisories/new) form, never a public issue.

## Pull requests

Every change comes with a test, and `./test.sh` passes: it runs the tests and requires every line of the package to run. Format with `binx fmt`, and say what changed in the README.

Two rules come before all others. **A moment is found once**: never twice, never lost, also on the nights when the clocks change (`tests/clocks_test.bx` compares with a slow way that looks at every minute). And **the package needs no permission**: `binx check --permissions cron.bx` says so.

- A change to the rules also runs with other random ones: `binx test tests/clocks_test.bx tests/rules_test.bx --seed 1`, and 2, 3...
- A change to the scheduler runs with `binx test tests/scheduler_test.bx --seeds 100`: other orders of its processes, without waiting for a real clock.
- The files of `tests/data/` are what Go and Rust answer. `tools/make.sh` makes them again. Don't edit them by hand.
- `rules/calendar.bx` only calculates, on numbers, so that LLVM compiles it. It knows no time zones, and `rules/rule.bx` knows no months.
- `running/plan.bx` decides what is due and asks no clock, so a test can say what time it is.

For anything bigger than a fix, open an issue first. One pull request per change.

Everything else (how to behave, what makes a good change) is in the [BinX contributing guide](https://github.com/binx-lang/compiler/blob/main/CONTRIBUTING.md).

## License of contributions

This repository is licensed under the [Apache License, Version 2.0](LICENSE). By sending a pull request, you agree that your contribution is licensed the same way (section 5 of the license), including its patent grant. Only send code you wrote yourself, or code whose license allows it.
