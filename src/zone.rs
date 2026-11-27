use chrono::{DateTime, Offset, TimeZone};
use chrono_tz::{OffsetName, Tz};

#[derive(Debug, Clone)]
pub enum Zone {
    Named(Tz),
    Fixed { seconds: i64, name: String },
}

impl Zone {
    pub fn utc_offset(&self, t: i64) -> (i64, String) {
        match self {
            Zone::Fixed { seconds, name } => (*seconds, name.clone()),
            Zone::Named(tz) => {
                let Some(dt) = DateTime::from_timestamp(t, 0) else {
                    return (0, "UTC".into());
                };
                let off = tz.offset_from_utc_datetime(&dt.naive_utc());
                let secs = off.fix().local_minus_utc() as i64;
                let name = off
                    .abbreviation()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| fixed_name(secs));
                (secs, name)
            }
        }
    }

    pub fn fixed(seconds: i64) -> Zone {
        Zone::Fixed { seconds, name: fixed_name(seconds) }
    }
}

pub fn fixed_name(seconds: i64) -> String {
    if seconds == 0 {
        return "UTC".into();
    }
    let sign = if seconds < 0 { '-' } else { '+' };
    let a = seconds.abs();
    let (h, m) = (a / 3600, (a % 3600) / 60);
    if m == 0 {
        format!("UTC{sign}{h}")
    } else {
        format!("UTC{sign}{h}:{m:02}")
    }
}

pub fn lookup(name: &str) -> Option<Zone> {
    let name = name.strip_prefix(':').unwrap_or(name).trim();
    if name.is_empty() {
        return None;
    }
    if let Ok(tz) = name.parse::<Tz>() {
        return Some(Zone::Named(tz));
    }
    Tz::from_str_insensitive(name).ok().map(Zone::Named)
}

pub fn local() -> Zone {
    if let Ok(tz) = std::env::var("TZ") {
        if let Some(z) = lookup(&tz) {
            return z;
        }
    }
    if let Ok(name) = iana_time_zone::get_timezone() {
        if let Some(z) = lookup(&name) {
            return z;
        }
    }
    Zone::Named(Tz::UTC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_zone_dst() {
        let z = lookup(":America/New_York").unwrap();
        assert_eq!(z.utc_offset(1719792000), (-4 * 3600, "EDT".to_string()));
        assert_eq!(z.utc_offset(1704067200), (-5 * 3600, "EST".to_string()));
    }

    #[test]
    fn case_insensitive_and_unknown() {
        assert!(lookup("europe/madrid").is_some());
        assert!(lookup("Local").is_none());
        assert!(lookup("UTC0").is_none());
    }

    #[test]
    fn fixed_names() {
        assert_eq!(fixed_name(0), "UTC");
        assert_eq!(fixed_name(-5 * 3600), "UTC-5");
        assert_eq!(fixed_name(19800), "UTC+5:30");
    }
}
