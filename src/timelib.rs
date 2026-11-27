use crate::state::{barf, Ctx};
use crate::timeutil::{gmtime, strftime, strftime_n, tm2gmt, Tm, DAYSECONDS, HOURSECONDS};
use crate::zone::Zone;

pub fn seconds2hhmm(seconds: i64) -> String {
    let (sign, s) = if seconds < 0 { ('-', -seconds) } else { ('+', seconds) };
    format!("{}{}:{:02}", sign, s / HOURSECONDS, (s % HOURSECONDS) / 60)
}

pub fn tz_time2sec(src: &str) -> (i64, &str) {
    let mut s = src.trim_start_matches(' ');
    if let Some(r) = s.strip_prefix('+') {
        s = r;
    }
    let neg = if let Some(r) = s.strip_prefix('-') {
        s = r;
        true
    } else {
        false
    };
    let mut total: i64 = 0;
    let mut mpy: i64 = 3600;
    loop {
        let digits = s.bytes().take_while(|b| b.is_ascii_digit()).count();
        let temp: i64 = s[..digits].bytes().fold(0i64, |a, b| a.saturating_mul(10).saturating_add((b - b'0') as i64));
        s = &s[digits..];
        total += temp * mpy;
        if let Some(r) = s.strip_prefix(':') {
            mpy /= 60;
            s = r;
        }
        if !s.bytes().next().map(|b| b.is_ascii_digit()).unwrap_or(false) {
            break;
        }
    }
    (if neg { -total } else { total }, s)
}

fn zone_time(zone: &Zone, t: i64) -> Tm {
    let (off, name) = zone.utc_offset(t);
    let mut tm = gmtime(t + off);
    tm.zone = name;
    tm
}

impl Ctx {
    pub fn tzlocaltime(&mut self, t: i64) -> Tm {
        let tm = zone_time(&self.zone, t);
        self.tz_last_name = tm.zone.clone();
        tm
    }

    pub fn tz_get_name(&self) -> String {
        self.tz_last_name.clone()
    }

    pub fn tmtime(&mut self, t: i64) -> Tm {
        if self.tadjust != 0 {
            let mut tm = gmtime(t + self.tadjust);
            tm.zone = format!("UTC{}", seconds2hhmm(self.tadjust));
            tm
        } else if self.utc != 0 {
            gmtime(t)
        } else {
            self.tzlocaltime(t)
        }
    }

    pub fn do_datestamp(&self, tm: &Tm) -> String {
        let mut fmt = String::new();
        if self.weekday != 0 {
            fmt.push_str("%a ");
        }
        if self.skinny < 1 && self.datemdy == 0 {
            fmt.push_str("%Y-");
        }
        fmt.push_str("%m-%d");
        if self.skinny < 1 && self.datemdy != 0 {
            fmt.push_str("-%Y");
        }
        strftime_n(&fmt, tm, 20)
    }

    pub fn do_timestamp(&self, tm: &Tm) -> String {
        let mut buf = if self.skinny == 2 {
            strftime_n("%H%M", tm, 20)
        } else if self.tadjust != 0 {
            if self.noampm != 0 {
                strftime_n("%H:%M", tm, 20)
            } else {
                strftime_n("%I:%M %p", tm, 20)
            }
        } else if self.utc != 0 {
            if self.skinny < 1 {
                strftime_n("%H:%M UTC", tm, 20)
            } else {
                strftime_n("%H:%M", tm, 20)
            }
        } else if self.skinny < 1 {
            let mut b = if self.noampm != 0 {
                strftime_n("%H:%M ", tm, 20)
            } else {
                strftime_n("%I:%M %p ", tm, 20)
            };
            b.push_str(&tm.zone);
            b
        } else if self.noampm != 0 {
            strftime_n("%H:%M", tm, 20)
        } else {
            strftime_n("%I:%M %p", tm, 20)
        };
        if self.skinny < 2 && buf.starts_with('0') {
            if self.text != 0 && self.banner == 0 {
                buf.replace_range(0..1, " ");
            } else {
                buf.remove(0);
            }
        }
        let mut bytes: Vec<char> = buf.chars().take(19).collect();
        if let Some(pos) = bytes.iter().position(|c| !(' '..='~').contains(c)) {
            bytes.truncate(pos);
        }
        let s: String = bytes.into_iter().collect();
        s.trim_end_matches(['\n', '\r', ' ']).to_string()
    }

    pub fn do_long_timestamp(&self, tm: &Tm) -> String {
        let d = self.do_datestamp(tm);
        let t = self.do_timestamp(tm);
        match t.strip_prefix(' ') {
            Some(rest) => format!("{d} {rest}"),
            None => format!("{d} {t}"),
        }
    }

    pub fn parse_time_string(&mut self, s: &str) -> i64 {
        let parts: Vec<Option<i64>> = s.splitn(5, ':').map(crate::util::c_atoi_prefix).collect();
        if parts.len() != 5 || parts.iter().any(|p| p.is_none()) {
            barf("Tidelib Fatal Error:  BADTIMESTAMP\nTimestamps must be of the form YYYY:MM:DD:HH:MM.");
        }
        let v: Vec<i64> = parts.into_iter().map(|p| p.unwrap_or(0)).collect();
        let (y, mo, d, h, mi) = (v[0], v[1], v[2], v[3], v[4]);
        let base = crate::timeutil::days_from_civil(y, 1, 1);
        let mut days = base;
        let mut month = mo - 1;
        let mut year = y;
        year += month.div_euclid(12);
        month = month.rem_euclid(12);
        if year != y || month != 0 {
            days = crate::timeutil::days_from_civil(year, month as u32 + 1, 1);
        }
        let naive = (days + d - 1) * DAYSECONDS + h * 3600 + mi * 60;
        if self.uutc != 0 {
            naive
        } else {
            local_to_utc(&self.local_zone, naive)
        }
    }

    pub fn prev_hour(&mut self, t: i64) -> i64 {
        if self.utc != 0 || self.tadjust != 0 {
            let mut tm = gmtime(t);
            tm.sec = 0;
            tm.min = 0;
            let mut temp = tm2gmt(tm.year, tm.mon, tm.mday, tm.hour, 0, 0) - (self.tadjust % HOURSECONDS);
            if temp <= t - HOURSECONDS {
                temp += HOURSECONDS;
            }
            if temp > t {
                temp -= HOURSECONDS;
            }
            return temp;
        }
        let mut t = t;
        loop {
            let tm = self.tzlocaltime(t);
            let temp = t - (tm.min as i64 * 60 + tm.sec as i64);
            let tm = self.tzlocaltime(temp);
            if tm.sec == 0 && tm.min == 0 {
                return temp;
            }
            let temp2 = temp + HOURSECONDS - (tm.min as i64 * 60 + tm.sec as i64);
            if temp2 > t - HOURSECONDS && temp2 <= t {
                let tm2 = self.tzlocaltime(temp2);
                if tm2.sec == 0 && tm2.min == 0 {
                    return temp2;
                }
            }
            t = temp;
        }
    }

    pub fn increment_hour(&mut self, t: i64) -> i64 {
        if self.utc != 0 || self.tadjust != 0 {
            return t + HOURSECONDS;
        }
        let mut t = t;
        loop {
            let temp = t + HOURSECONDS;
            let tm = self.tzlocaltime(temp);
            if tm.sec == 0 && tm.min == 0 {
                return temp;
            }
            let temp2 = temp - (tm.min as i64 * 60 + tm.sec as i64);
            if temp2 > t && temp2 <= t + HOURSECONDS {
                let tm2 = self.tzlocaltime(temp2);
                if tm2.sec == 0 && tm2.min == 0 {
                    return temp2;
                }
            }
            t = temp;
        }
    }

    pub fn prev_day(&mut self, t: i64) -> i64 {
        if self.utc != 0 || self.tadjust != 0 {
            let tm = gmtime(t);
            let mut temp = tm2gmt(tm.year, tm.mon, tm.mday, 0, 0, 0) - self.tadjust;
            if temp <= t - DAYSECONDS {
                temp += DAYSECONDS;
            }
            if temp > t {
                temp -= DAYSECONDS;
            }
            return temp;
        }
        let mut t = t;
        loop {
            let tm = self.tzlocaltime(t);
            let today = tm.mday;
            let temp = t - (tm.hour as i64 * HOURSECONDS + tm.min as i64 * 60 + tm.sec as i64);
            let tm = self.tzlocaltime(temp);
            if tm.hour == 0 && tm.sec == 0 && tm.min == 0 {
                return temp;
            }
            if tm.mday != today {
                return temp + DAYSECONDS - (tm.hour as i64 * HOURSECONDS + tm.min as i64 * 60 + tm.sec as i64);
            }
            t = temp;
        }
    }

    pub fn increment_day(&mut self, t: i64) -> i64 {
        if self.utc != 0 || self.tadjust != 0 {
            return t + DAYSECONDS;
        }
        let mut t = t;
        loop {
            let tm = self.tzlocaltime(t);
            let today = tm.mday;
            let temp = t + DAYSECONDS;
            let tm = self.tzlocaltime(temp);
            if tm.hour == 0 && tm.sec == 0 && tm.min == 0 {
                return temp;
            }
            if tm.mday != today {
                return self.prev_day(temp);
            }
            t = temp;
        }
    }

    pub fn sunday_month(&mut self, t: i64) -> i64 {
        let mut t = t;
        let mut tm = self.tmtime(t);
        let mut almost_done = tm.mday == 1;
        while tm.wday != 0 || !almost_done {
            t = self.prev_day(t - 1);
            tm = self.tmtime(t);
            if tm.mday == 1 {
                almost_done = true;
            }
        }
        t
    }

    pub fn strftime_tm(&mut self, fmt: &str, t: i64) -> String {
        let tm = self.tmtime(t);
        strftime(fmt, &tm)
    }
}

pub fn local_to_utc(zone: &Zone, naive: i64) -> i64 {
    let (off1, _) = zone.utc_offset(naive);
    let guess = naive - off1;
    let (off2, _) = zone.utc_offset(guess);
    if off2 == off1 {
        return guess;
    }
    let guess2 = naive - off2;
    let (off3, _) = zone.utc_offset(guess2);
    if off3 == off2 {
        guess2
    } else {
        naive - off1.max(off2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hhmm_strings() {
        assert_eq!(seconds2hhmm(3120), "+0:52");
        assert_eq!(seconds2hhmm(-5400), "-1:30");
        assert_eq!(tz_time2sec("-5:30").0, -19800);
        assert_eq!(tz_time2sec("+2").0, 7200);
        assert_eq!(tz_time2sec("1:02:03").0, 3723);
    }

    #[test]
    fn local_conversion_dst() {
        let z = crate::zone::lookup("America/New_York").unwrap();
        let naive = tm2gmt(2024, 6, 1, 12, 0, 0);
        assert_eq!(local_to_utc(&z, naive), naive + 4 * 3600);
        let naive = tm2gmt(2024, 0, 1, 12, 0, 0);
        assert_eq!(local_to_utc(&z, naive), naive + 5 * 3600);
    }

    #[test]
    fn day_boundaries_in_zone() {
        let mut c = Ctx::new();
        c.zone = crate::zone::lookup("America/New_York").unwrap();
        c.utc = 0;
        let t = tm2gmt(2024, 2, 10, 15, 0, 0);
        let d = c.prev_day(t);
        assert_eq!(d, tm2gmt(2024, 2, 10, 5, 0, 0));
        let start = tm2gmt(2024, 2, 9, 5, 0, 0);
        assert_eq!(c.increment_day(start), tm2gmt(2024, 2, 10, 5, 0, 0));
        assert_eq!(c.increment_day(d), tm2gmt(2024, 2, 11, 4, 0, 0));
        assert_eq!(c.tmtime(d).zone, "EST");
        assert_eq!(c.tmtime(tm2gmt(2024, 2, 11, 4, 0, 0)).zone, "EDT");
    }
}
