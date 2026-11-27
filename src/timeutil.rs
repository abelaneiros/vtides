pub const DAYSECONDS: i64 = 86400;
pub const HOURSECONDS: i64 = 3600;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tm {
    pub year: i64,
    pub mon: u32,
    pub mday: u32,
    pub hour: u32,
    pub min: u32,
    pub sec: u32,
    pub wday: u32,
    pub yday: u32,
    pub zone: String,
}

pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
    }
}

pub fn gmtime(t: i64) -> Tm {
    let days = t.div_euclid(DAYSECONDS);
    let secs = t.rem_euclid(DAYSECONDS);
    let (y, m, d) = civil_from_days(days);
    let wday = (days + 4).rem_euclid(7) as u32;
    let yday = (days - days_from_civil(y, 1, 1)) as u32;
    Tm {
        year: y,
        mon: m - 1,
        mday: d,
        hour: (secs / 3600) as u32,
        min: ((secs % 3600) / 60) as u32,
        sec: (secs % 60) as u32,
        wday,
        yday,
        zone: "UTC".into(),
    }
}

pub fn tm2gmt(year: i64, mon0: u32, mday: u32, hour: u32, min: u32, sec: u32) -> i64 {
    let days = days_from_civil(year, mon0 + 1, 1) + mday as i64 - 1;
    days * DAYSECONDS + hour as i64 * 3600 + min as i64 * 60 + sec as i64
}

pub fn year_of(t: i64) -> i64 {
    civil_from_days(t.div_euclid(DAYSECONDS)).0
}

pub fn year_start(year: i64) -> i64 {
    days_from_civil(year, 1, 1) * DAYSECONDS
}

const WDAY_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WDAY_LONG: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MON_SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MON_LONG: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
    "November", "December",
];

pub fn strftime(fmt: &str, tm: &Tm) -> String {
    let mut out = String::new();
    let mut chars = fmt.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('a') => out.push_str(WDAY_SHORT[tm.wday as usize % 7]),
            Some('A') => out.push_str(WDAY_LONG[tm.wday as usize % 7]),
            Some('b') => out.push_str(MON_SHORT[tm.mon as usize % 12]),
            Some('B') => out.push_str(MON_LONG[tm.mon as usize % 12]),
            Some('Y') => out.push_str(&tm.year.to_string()),
            Some('m') => out.push_str(&format!("{:02}", tm.mon + 1)),
            Some('d') => out.push_str(&format!("{:02}", tm.mday)),
            Some('H') => out.push_str(&format!("{:02}", tm.hour)),
            Some('M') => out.push_str(&format!("{:02}", tm.min)),
            Some('S') => out.push_str(&format!("{:02}", tm.sec)),
            Some('I') => {
                let h = tm.hour % 12;
                out.push_str(&format!("{:02}", if h == 0 { 12 } else { h }));
            }
            Some('p') => out.push_str(if tm.hour < 12 { "AM" } else { "PM" }),
            Some('Z') => out.push_str(&tm.zone),
            Some('%') => out.push('%'),
            Some(other) => {
                out.push('%');
                out.push(other);
            }
            None => out.push('%'),
        }
    }
    out
}

pub fn strftime_n(fmt: &str, tm: &Tm, max: usize) -> String {
    let s = strftime(fmt, tm);
    if s.len() >= max {
        String::new()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_roundtrip() {
        for z in [-1_000_000i64, -719468, -1, 0, 1, 10957, 24837, 1_000_000] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11017);
    }

    #[test]
    fn gmtime_fields() {
        let tm = gmtime(1719792000);
        assert_eq!((tm.year, tm.mon, tm.mday, tm.hour, tm.wday), (2024, 6, 1, 0, 1));
        let tm = gmtime(-1);
        assert_eq!((tm.year, tm.mon, tm.mday, tm.hour, tm.min, tm.sec), (1969, 11, 31, 23, 59, 59));
        assert_eq!(year_of(year_start(2099) + 5), 2099);
        assert_eq!(year_of(year_start(1700) - 1), 1699);
    }

    #[test]
    fn strftime_formats() {
        let tm = gmtime(tm2gmt(2024, 6, 1, 13, 5, 0));
        assert_eq!(strftime("%a %Y-%m-%d %I:%M %p", &tm), "Mon 2024-07-01 01:05 PM");
        assert_eq!(strftime("%A %B %H%M", &tm), "Monday July 1305");
    }
}
