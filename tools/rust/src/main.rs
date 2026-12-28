// Moments of random rules, as the crate `croner` gives them, forwards and
// backwards, one line of JSON each: with L, W, # and years, and in zones that
// change their clocks.
use chrono::{DateTime, TimeZone};
use chrono_tz::Tz;
use croner::parser::{CronParser, Seconds, Year};

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn field(&mut self, low: u64, high: u64, any: u64) -> String {
        if self.below(100) < any {
            return "*".into();
        }
        let mut items = vec![];
        for _ in 0..1 + self.below(3) {
            let a = low + self.below(high - low + 1);
            items.push(match self.below(5) {
                0 => format!("{}-{}", a, a + self.below(high - a + 1)),
                1 => format!("*/{}", 2 + self.below(high / 2)),
                _ => a.to_string(),
            });
        }
        items.join(",")
    }

    fn day(&mut self) -> String {
        match self.below(6) {
            0 => "L".into(),
            1 => format!("{}W", 1 + self.below(31)),
            2 => format!("{},L", 1 + self.below(28)),
            _ => self.field(1, 31, 60),
        }
    }

    fn weekday(&mut self) -> String {
        let d = self.below(7);
        match self.below(6) {
            0 => format!("{}#{}", d, 1 + self.below(5)),
            1 => format!("{}L", d),
            2 => format!("{},{}#{}", self.below(7), d, 1 + self.below(5)),
            _ => self.field(0, 7, 60),
        }
    }
}

fn list(all: &[i64]) -> String {
    let texts: Vec<String> = all.iter().map(|n| n.to_string()).collect();
    texts.join(",")
}

fn main() {
    let mut random = Random(20270101);
    let zones = ["UTC", "America/Montreal", "Europe/Paris", "Australia/Lord_Howe", "America/St_Johns", "Asia/Tokyo"];
    // Close to a change of the clocks: Montreal, Paris and Lord Howe Island.
    let changes = [1772953200i64, 1793512800, 1774746000, 1792890000, 1775314800, 1790953200];
    for i in 0..6000 {
        let both = i % 5 == 0;
        let near = i % 2 == 0;
        let mut rule = if near {
            format!("{} {} * * *", random.field(0, 59, 20), random.field(0, 3, 20))
        } else {
            format!("{} {} {} {} {}", random.field(0, 59, 20), random.field(0, 23, 30), random.day(), random.field(1, 12, 60), random.weekday())
        };
        if i % 3 == 0 {
            rule = format!("{} {}", random.field(0, 59, 20), rule);
            if i % 9 == 0 && !near {
                rule = format!("{} {}", rule, random.field(2026, 2050, 0).replace("*/", "2026-2050/"));
            }
        }
        let zone: Tz = zones[random.below(6) as usize].parse().unwrap();
        let from = if near {
            changes[random.below(6) as usize] + random.below(86400) as i64 - 43200
        } else {
            1767225600 + random.below(10 * 365 * 86400) as i64
        };
        let parser = CronParser::builder().seconds(Seconds::Optional).year(Year::Optional).dom_and_dow(both).build();
        let cron = parser.parse(&rule).unwrap_or_else(|e| panic!("{rule}: {e}"));

        let start: DateTime<Tz> = zone.timestamp_opt(from, 0).unwrap();
        let (mut next, mut previous) = (vec![], vec![]);
        let mut at = start;
        while next.len() < 4 {
            match cron.find_next_occurrence(&at, false) {
                Ok(t) => { next.push(t.timestamp()); at = t }
                Err(_) => break,
            }
        }
        at = start;
        while previous.len() < 4 {
            match cron.find_previous_occurrence(&at, false) {
                Ok(t) => { previous.push(t.timestamp()); at = t }
                Err(_) => break,
            }
        }
        println!("{{\"rule\":\"{rule}\",\"zone\":\"{zone}\",\"both\":{both},\"from\":{from},\"next\":[{}],\"previous\":[{}]}}", list(&next), list(&previous));
    }
}
