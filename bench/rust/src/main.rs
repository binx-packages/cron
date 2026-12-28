// As bench/speed.bx, with the crates `croner` and `cron`: the first argument
// says which.
use chrono::{DateTime, TimeZone};
use chrono_tz::Tz;
use std::hint::black_box;
use std::str::FromStr;
use std::time::Instant;

const RULES: [&str; 4] = ["*/5 * * * *", "30 2 * * 1-5", "0 0 1 1,7 *", "0 0 29 2 *"];
const LONG: &str = "*/10 9-17 1,15 jan-jun mon-fri";

fn time(name: &str, each: usize, mut work: impl FnMut() -> i64) {
    let (mut best, mut sum) = (u128::MAX, 0);
    for _ in 0..7 {
        let began = Instant::now();
        sum = black_box(work());
        best = best.min(began.elapsed().as_nanos());
    }
    println!("{name}\t{}\t{sum}", best / each as u128);
}

fn walk(start: &DateTime<Tz>, next: impl Fn(&DateTime<Tz>) -> Option<DateTime<Tz>>) -> i64 {
    let (mut at, mut sum) = (*start, 0);
    for i in 0..20000 {
        if let Some(t) = next(&at) {
            at = t;
        }
        if i % 50 == 49 {
            sum += at.timestamp();
            at = *start;
        }
    }
    sum
}

fn main() {
    let zone: Tz = "America/Montreal".parse().unwrap();
    let start = zone.timestamp_opt(1798779600, 0).unwrap();
    let croner = std::env::args().nth(1).as_deref() == Some("croner");
    for text in RULES {
        let name = format!("next of {text}");
        if croner {
            let rule = croner::Cron::from_str(text).unwrap();
            time(&name, 20000, || walk(&start, |at| rule.find_next_occurrence(at, false).ok()));
        } else {
            // It wants the seconds, and counts Sunday as 1.
            let rule = cron::Schedule::from_str(&format!("0 {}", text.replace("1-5", "2-6"))).unwrap();
            time(&name, 20000, || walk(&start, |at| rule.after(at).next()));
        }
    }
    time("reading a rule", 5000, || {
        (0..5000).filter(|_| if croner { croner::Cron::from_str(black_box(LONG)).is_ok() } else { cron::Schedule::from_str(black_box(&format!("0 {LONG}"))).is_ok() }).count() as i64
    });
}
