//! Aodh time constraints (an alarm's evaluation windows) as the *Schedule* step edits them:
//! days, a start and an end time, or a raw cron start and a duration. Pure: what the editor
//! shows, what the dialog submits and what the server checks are all computed here.

use super::*;

/// Monday-first day indexes (0 = Monday … 6 = Sunday), as the day chips show them.
pub const WEEKDAYS: [u8; 5] = [0, 1, 2, 3, 4];
/// Saturday and Sunday.
pub const WEEKEND: [u8; 2] = [5, 6];

/// A window as the *Schedule* step edits it. Times stay text while typed, so a half-typed
/// `09:` isn't lost; [`WindowRow::constraint`] turns the row into Aodh's form on submit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WindowRow {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// IANA name (`Europe/Madrid`); empty = UTC, as Aodh treats it.
    #[serde(default)]
    pub timezone: String,
    /// Edited as a raw cron start and a duration instead of days and times.
    #[serde(default)]
    pub custom: bool,
    /// Monday-first indexes (see [`WEEKDAYS`]); empty or all seven = every day.
    #[serde(default)]
    pub days: Vec<u8>,
    /// `HH:MM`.
    #[serde(default)]
    pub from: String,
    /// `HH:MM`; at or before `from` = the next day.
    #[serde(default)]
    pub until: String,
    /// The custom cron start.
    #[serde(default)]
    pub cron: String,
    /// The custom duration, in minutes.
    #[serde(default)]
    pub minutes: String,
}

/// Minutes since midnight of an `HH:MM` time, if it is one.
pub fn clock_minutes(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    if !(1..=2).contains(&h.len()) || m.len() != 2 {
        return None;
    }
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// `HH:MM` of minutes since midnight (wrapping at a day).
pub fn clock(minutes: u32) -> String {
    let m = minutes % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// The day-of-week field of a cron start for Monday-first `days`: Sunday-first numbers
/// (Aodh's croniter, as cron: 0 = Sunday), with runs as ranges (`1-5`, `0,6`); `*` for none
/// or all seven.
pub fn cron_days(days: &[u8]) -> String {
    let mut on: Vec<u8> = days.iter().filter(|d| **d < 7).map(|d| (d + 1) % 7).collect();
    on.sort_unstable();
    on.dedup();
    if on.is_empty() || on.len() == 7 {
        return "*".into();
    }
    let mut parts = Vec::new();
    let mut i = 0;
    while i < on.len() {
        let start = on[i];
        while i + 1 < on.len() && on[i + 1] == on[i] + 1 {
            i += 1;
        }
        let end = on[i];
        parts.push(match end - start {
            0 => start.to_string(),
            1 => format!("{start},{end}"),
            _ => format!("{start}-{end}"),
        });
        i += 1;
    }
    parts.join(",")
}

/// The Monday-first days of a cron day-of-week field: numbers 0–7 (0 and 7 are Sunday), names
/// (`mon`…`sun`), ranges and lists; `None` for anything else (steps, `L`, `#`).
fn parse_cron_days(field: &str) -> Option<Vec<u8>> {
    if field == "*" || field == "?" {
        return Some(vec![]);
    }
    const NAMES: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
    let num = |s: &str| -> Option<u8> {
        let s = s.to_ascii_lowercase();
        let n = match NAMES.iter().position(|n| *n == s) {
            Some(i) => i as u8,
            None => s.parse().ok()?,
        };
        (n <= 7).then_some(n % 7)
    };
    let mut sunday_first = Vec::new();
    for part in field.split(',') {
        match part.split_once('-') {
            Some((a, b)) => {
                let (a, b) = (num(a)?, num(b)?);
                // `5-7` is Friday to Sunday: 7 became 0 above.
                let b = if b == 0 && a > 0 { 7 } else { b };
                if a > b {
                    return None;
                }
                sunday_first.extend((a..=b).map(|d| d % 7));
            }
            None => sunday_first.push(num(part)?),
        }
    }
    let mut days: Vec<u8> = sunday_first.into_iter().map(|d| (d + 6) % 7).collect();
    days.sort_unstable();
    days.dedup();
    Some(if days.len() == 7 { vec![] } else { days })
}

impl WindowRow {
    /// The row a stored constraint opens as: days and times when its start is
    /// `M H * * <days>` and it lasts a whole number of minutes up to a day, else custom.
    pub fn from_constraint(c: &AlarmTimeConstraint) -> Self {
        let mut row = WindowRow {
            name: c.name.clone(),
            description: c.description.clone().unwrap_or_default(),
            timezone: c.timezone.clone().unwrap_or_default(),
            cron: c.start.clone(),
            minutes: c.duration.map(|d| (d / 60).to_string()).unwrap_or_default(),
            ..Default::default()
        };
        let f: Vec<&str> = c.start.split_whitespace().collect();
        let simple = (|| {
            let duration = c.duration.filter(|d| *d > 0 && *d <= 86_400 && d % 60 == 0)?;
            if f.len() != 5 || f[2] != "*" || f[3] != "*" {
                return None;
            }
            let (m, h): (u32, u32) = (f[0].parse().ok()?, f[1].parse().ok()?);
            if m > 59 || h > 23 {
                return None;
            }
            let days = parse_cron_days(f[4])?;
            let from = h * 60 + m;
            Some((days, clock(from), clock(from + duration as u32 / 60)))
        })();
        match simple {
            Some((days, from, until)) => {
                row.days = days;
                row.from = from;
                row.until = until;
            }
            None => row.custom = true,
        }
        row
    }

    /// A new window: weekdays, 09:00 to 18:00, UTC.
    pub fn new(name: impl Into<String>) -> Self {
        WindowRow {
            name: name.into(),
            days: WEEKDAYS.to_vec(),
            from: "09:00".into(),
            until: "18:00".into(),
            ..Default::default()
        }
    }

    /// The window's length in minutes from its times: `until` at or before `from` runs into
    /// the next day (equal times = a whole day).
    pub fn span_minutes(&self) -> Option<u32> {
        let (f, u) = (clock_minutes(&self.from)?, clock_minutes(&self.until)?);
        Some(if u > f { u - f } else { u + 1440 - f })
    }

    /// The cron start and the duration in seconds this row stands for.
    pub fn schedule(&self) -> Result<(String, i64), String> {
        if self.custom {
            let start = self.cron.split_whitespace().collect::<Vec<_>>().join(" ");
            check_cron(&start)?;
            let minutes: i64 = self
                .minutes
                .trim()
                .parse()
                .ok()
                .filter(|m| *m > 0)
                .ok_or("the duration must be a whole number of minutes above 0")?;
            return Ok((start, minutes * 60));
        }
        let from = clock_minutes(&self.from).ok_or("the start time must be HH:MM")?;
        clock_minutes(&self.until).ok_or("the end time must be HH:MM")?;
        let span = self.span_minutes().unwrap_or(0);
        Ok((
            format!("{} {} * * {}", from % 60, from / 60, cron_days(&self.days)),
            i64::from(span) * 60,
        ))
    }

    /// The row as Aodh stores it, or what is wrong with it.
    pub fn constraint(&self) -> Result<AlarmTimeConstraint, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("every time window needs a name".into());
        }
        let (start, duration) = self.schedule().map_err(|e| format!("{name}: {e}"))?;
        let opt = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty());
        Ok(AlarmTimeConstraint {
            name: name.to_string(),
            start,
            duration: Some(duration),
            timezone: opt(&self.timezone),
            description: opt(&self.description),
        })
    }
}

/// A light check of a cron start before Aodh's own (croniter): five fields, or six with
/// seconds, each made of digits, names and `* , - / ? L W #`.
pub fn check_cron(s: &str) -> Result<(), String> {
    let fields: Vec<&str> = s.split_whitespace().collect();
    if !(5..=6).contains(&fields.len()) {
        return Err(format!(
            "the cron start needs 5 fields (minute hour day month weekday): {s:?}"
        ));
    }
    let ok = |f: &&str| f.chars().all(|c| c.is_ascii_alphanumeric() || "*,-/?#".contains(c));
    if !fields.iter().all(ok) {
        return Err(format!("the cron start has characters cron doesn't use: {s:?}"));
    }
    Ok(())
}

/// What Aodh would refuse in a set of windows: a name missing or repeated (Aodh rejects
/// duplicates), a bad start, a duration not above 0, a timezone that is not a zone name.
pub fn check_time_constraints(list: &[AlarmTimeConstraint]) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for c in list {
        let name = c.name.trim();
        if name.is_empty() {
            return Err("every time window needs a name".into());
        }
        if !seen.insert(name) {
            return Err(format!("two time windows are called {name}"));
        }
        check_cron(&c.start).map_err(|e| format!("{name}: {e}"))?;
        if !c.duration.is_some_and(|d| d > 0) {
            return Err(format!("{name}: the duration must be above 0"));
        }
        if let Some(z) = &c.timezone
            && !z.chars().all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c))
        {
            return Err(format!("{name}: {z:?} is not a timezone name such as Europe/Madrid"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tc(start: &str, duration: i64) -> AlarmTimeConstraint {
        AlarmTimeConstraint {
            name: "w".into(),
            start: start.into(),
            duration: Some(duration),
            timezone: Some("Europe/Madrid".into()),
            description: None,
        }
    }

    #[test]
    fn days_become_sunday_first_cron_ranges() {
        assert_eq!(cron_days(&WEEKDAYS), "1-5");
        assert_eq!(cron_days(&WEEKEND), "0,6");
        assert_eq!(cron_days(&[]), "*");
        assert_eq!(cron_days(&[0, 1, 2, 3, 4, 5, 6]), "*");
        assert_eq!(cron_days(&[0, 2, 3, 4]), "1,3-5");
        assert_eq!(cron_days(&[4, 5, 6]), "0,5,6", "Fri–Sun: Sunday is 0");
    }

    #[test]
    fn a_simple_start_opens_as_days_and_times() {
        let r = WindowRow::from_constraint(&tc("0 9 * * 1-5", 32_400));
        assert!(!r.custom);
        assert_eq!(
            (r.days.clone(), r.from.as_str(), r.until.as_str()),
            (WEEKDAYS.to_vec(), "09:00", "18:00")
        );
        assert_eq!(r.timezone, "Europe/Madrid");
        assert_eq!(r.constraint().unwrap(), tc("0 9 * * 1-5", 32_400), "round trip");

        let night = WindowRow::from_constraint(&tc("30 22 * * sat,sun", 8 * 3600));
        assert_eq!(
            (night.days.clone(), night.from.as_str(), night.until.as_str()),
            (WEEKEND.to_vec(), "22:30", "06:30")
        );
        assert_eq!(night.span_minutes(), Some(480), "past midnight");
        assert_eq!(night.constraint().unwrap().start, "30 22 * * 0,6");

        assert_eq!(
            WindowRow::from_constraint(&tc("0 0 * * 5-7", 60)).days,
            [4, 5, 6],
            "7 is Sunday"
        );
        assert!(WindowRow::from_constraint(&tc("0 0 * * *", 86_400)).days.is_empty());
    }

    #[test]
    fn anything_else_opens_as_custom_cron() {
        for (start, duration) in [
            ("0 9 1 * *", 3600),     // a day of the month
            ("*/15 * * * *", 300),   // a step
            ("0 9 * * 1-5", 90_000), // longer than a day
            ("0 9 * * 1-5", 90),     // not whole minutes
            ("0 9 * * 1#2", 3600),   // the second Monday
            ("0 0 9 * * 1-5", 3600), // six fields
        ] {
            let r = WindowRow::from_constraint(&tc(start, duration));
            assert!(r.custom, "{start} for {duration} s");
            assert_eq!(r.cron, start);
        }
        let r = WindowRow::from_constraint(&tc("*/15 * * * *", 300));
        assert_eq!(r.constraint().unwrap(), tc("*/15 * * * *", 300), "kept as it was");
    }

    #[test]
    fn rows_are_checked() {
        let bad = |f: fn(&mut WindowRow)| {
            let mut r = WindowRow::new("office");
            f(&mut r);
            r.constraint().is_err()
        };
        assert!(!bad(|_| {}));
        assert!(bad(|r| r.name = " ".into()));
        assert!(bad(|r| r.from = "9".into()));
        assert!(bad(|r| r.until = "24:00".into()));
        assert!(bad(|r| {
            r.custom = true;
            r.cron = "0 9 * *".into();
            r.minutes = "60".into();
        }));
        assert!(bad(|r| {
            r.custom = true;
            r.cron = "0 9 * * *".into();
            r.minutes = "0".into();
        }));
        let same = WindowRow {
            from: "08:00".into(),
            until: "08:00".into(),
            ..WindowRow::new("x")
        };
        assert_eq!(
            same.constraint().unwrap().duration,
            Some(86_400),
            "equal times: a whole day"
        );
        let custom = WindowRow {
            custom: true,
            cron: " 0  9 * * 1 ".into(),
            minutes: "90".into(),
            description: " lunch ".into(),
            ..WindowRow::new("x")
        };
        let c = custom.constraint().unwrap();
        assert_eq!(
            (c.start.as_str(), c.duration, c.description.as_deref(), c.timezone),
            ("0 9 * * 1", Some(5400), Some("lunch"), None)
        );
    }

    #[test]
    fn constraint_lists_are_checked_like_aodh() {
        assert!(check_time_constraints(&[tc("0 9 * * 1-5", 60)]).is_ok());
        assert!(
            check_time_constraints(&[tc("0 9 * * 1-5", 60), tc("0 1 * * *", 60)]).is_err(),
            "same name"
        );
        assert!(check_time_constraints(&[tc("0 9 * * 1-5", 0)]).is_err());
        assert!(check_time_constraints(&[tc("0 9 * *", 60)]).is_err());
        let mut z = tc("0 9 * * *", 60);
        z.timezone = Some("Madrid time".into());
        assert!(check_time_constraints(&[z]).is_err());
    }
}
