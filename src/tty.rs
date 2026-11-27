use crate::astro::next_moon_phase;
use crate::state::Ctx;
use crate::timelib::seconds2hhmm;
use crate::timeutil::{gmtime, strftime, strftime_n, DAYSECONDS};
use crate::util::{fmt_fixed, fmt_space};

pub const TEXTWIDTH: usize = 73;
const TEXTHEIGHT: usize = 14;
const TTEXTHEIGHT: i32 = 10;
const MAXTIDESPERDAY: usize = 25;
const DAYWIDTH: usize = 11;
const BANNERWIDTH: i32 = 68;
const BANNERSTART: i32 = 11;

fn c_printf_g_f(v: f64) -> String {
    format!("{:.6}", v)
}

impl Ctx {
    fn do_tty_header(&mut self, csv: bool) {
        let mut out = String::new();
        out.push_str(&format!("{}\n", self.custom_name.clone().unwrap_or_default()));
        if self.ihttimeoff != 0
            || self.ilttimeoff != 0
            || self.ihtleveloff != 0.0
            || self.iltleveloff != 0.0
            || self.ihlevelmult != 1.0
            || self.illevelmult != 1.0
        {
            match self.location.find(" + ") {
                Some(brk) if self.location.len() > 80 => {
                    out.push_str(&format!("{}\n  {}\n", &self.location[..brk], &self.location[brk + 1..]));
                }
                _ => out.push_str(&format!("{}\n", self.location)),
            }
        }
        out.push_str(&format!("Units are {}", self.units));
        if self.tadjust != 0 {
            out.push_str(&format!(", timezone is UTC{}", seconds2hhmm(self.tadjust)));
        } else if self.calendar != 0 || csv || self.skinny != 0 {
            if self.utc != 0 {
                out.push_str(", timezone is UTC");
            } else {
                let ft = self.faketime.unwrap_or(0);
                self.tmtime(ft);
                out.push_str(&format!(", initial timezone is {}", self.tz_get_name()));
            }
        }
        out.push('\n');
        if self.mark != 0 && !self.iscurrent {
            out.push_str(&format!("Mark level: {:.2}\n", self.marklev));
        }
        self.print(&out);
    }

    fn do_csv_line(&mut self, tide_time: i64, tide_level: f64, desc: char) {
        let tm = self.tmtime(tide_time);
        let mut ts = strftime("%Y,%m,%d,%H,%M", &tm);
        ts.push_str(&format!(",{:.2}", tide_level));
        if desc.is_ascii_alphabetic() {
            ts.push_str(&format!(",{desc}\n"));
        } else {
            ts.push('\n');
        }
        self.print(&ts);
    }

    fn get_event_chr(&self, event_type: i32) -> char {
        if self.iscurrent {
            match event_type {
                1 => 'E',
                2 => 'F',
                _ => 'S',
            }
        } else {
            match event_type {
                1 => 'L',
                2 => 'H',
                4 => 'F',
                _ => 'R',
            }
        }
    }

    pub fn list_tides(&mut self, csv: bool) {
        let ft = self.faketime.unwrap_or(0);
        self.next_ht = self.prev_day(ft) - (self.httimeoff + self.lttimeoff) / 2;
        let (high, low, rise, fall) = if self.iscurrent {
            ("  Max Flood", "    Max Ebb", "Slack Water", "Slack Water")
        } else {
            ("  High Tide", "   Low Tide", "     Rising", "    Falling")
        };
        self.do_tty_header(csv);
        if self.text < 1 {
            self.text = 21;
        }
        let mut prev_ht_date = String::new();
        let mut a = self.text + 1;
        let mut moon_time = self.next_ht;
        let mut moon = next_moon_phase(&mut moon_time, -1);
        while a > 0 {
            let event_type = self.update_high_tide();
            if self.next_ht_date != prev_ht_date {
                a -= 1;
                if a != 0 && !csv {
                    let adj = self.next_ht_adj;
                    let daynm = self.strftime_tm("%A", adj);
                    let mut s_moon_phase = "";
                    if self.moon_phase(&mut moon_time, &mut moon, adj) {
                        s_moon_phase = match moon {
                            0 => "New Moon",
                            1 => "First Quarter Moon",
                            2 => "Full Moon",
                            3 => "Last Quarter Moon",
                            _ => "",
                        };
                    }
                    let line = format!("\n{} {}   {}\n", daynm, self.next_ht_date, s_moon_phase);
                    self.print(&line);
                    if self.sun_moon != 0 {
                        let s_sun = self.s_sunrise_set(adj);
                        let s_moon = self.s_moonrise_set(adj);
                        self.print(&format!("{s_sun}\n{s_moon}\n"));
                    }
                }
                prev_ht_date = self.next_ht_date.clone();
            }
            if a != 0 {
                let adj = self.next_ht_adj;
                if csv {
                    let lvl = self.time2asecondary(adj);
                    let c = self.get_event_chr(event_type);
                    self.do_csv_line(adj, lvl, c);
                } else {
                    let order: [(bool, &str); 6] = [
                        ((event_type & 4) != 0 && (event_type & 1) != 0, fall),
                        ((event_type & 8) != 0 && (event_type & 2) != 0, rise),
                        ((event_type & 1) != 0, low),
                        ((event_type & 2) != 0, high),
                        ((event_type & 4) != 0 && (event_type & 1) == 0, fall),
                        ((event_type & 8) != 0 && (event_type & 2) == 0, rise),
                    ];
                    for (cond, label) in order {
                        if cond {
                            let lvl = self.time2asecondary(adj);
                            let line = format!("{}:  {} {}\n", label, self.next_ht_text, fmt_space(lvl, 5, 1));
                            self.print(&line);
                        }
                    }
                }
            }
        }
        self.print("\n");
    }

    pub fn do_incremental(&mut self, csv: bool) {
        let ft = self.faketime.unwrap_or(0);
        let mut incr_time = self.prev_day(ft);
        self.do_tty_header(csv);
        let incr = if self.incremental_tides > 0 { self.incremental_tides } else { self.increment_step };
        let mut a = self.num_days + 1;
        let mut prev_date = String::new();
        while a > 0 {
            let tm = self.tmtime(incr_time);
            let timetx = self.do_timestamp(&tm);
            let mut datetx = self.do_datestamp(&tm);
            if datetx != prev_date {
                a -= 1;
                if a != 0 {
                    prev_date = datetx.clone();
                    if !csv {
                        self.print("\n");
                    }
                }
            } else {
                datetx.clear();
            }
            if a != 0 {
                let lvl = self.time2asecondary(incr_time);
                if csv {
                    self.do_csv_line(incr_time, lvl, '\0');
                } else {
                    let line = format!("{} {} {}\n", fmt_space(lvl, 6, 2), timetx, datetx);
                    self.print(&line);
                }
            }
            incr_time += incr as i64 * 60;
        }
    }

    fn do_one_calendar_tide(&mut self, week: &mut [Vec<u8>], dayofweek: usize, tidenumber: usize, event_type: i32) {
        if tidenumber + 1 >= MAXTIDESPERDAY {
            return;
        }
        let row = &mut week[1 + tidenumber];
        let base = dayofweek * DAYWIDTH;
        let put = |row: &mut Vec<u8>, pos: usize, c: u8| {
            if pos >= row.len() {
                row.resize(pos + 1, b' ');
            }
            row[pos] = c;
        };
        put(row, base, self.get_event_chr(event_type) as u8);
        for (x, c) in self.next_ht_text.bytes().enumerate() {
            put(row, base + x + 1, c);
        }
        let adj = self.next_ht_adj;
        let temp = fmt_space(self.time2asecondary(adj), 5, 1);
        let row = &mut week[1 + tidenumber];
        for (x, c) in temp.bytes().enumerate() {
            put(row, base + x + 5, c);
        }
    }

    fn do_calendar_day(&mut self, week: &mut [Vec<u8>], stop: i64, dayofweek: usize, maxline: &mut usize, event_type: &mut i32) {
        let mut tidenumber = 0usize;
        while self.next_ht_adj < stop {
            if tidenumber == 0 {
                let mut date_str = String::from("   ");
                let adj = self.next_ht_adj;
                let mut moon_time = self.prev_day(adj);
                let mut moon = next_moon_phase(&mut moon_time, -1);
                if self.moon_phase(&mut moon_time, &mut moon, adj) {
                    match moon {
                        0 => date_str = "New ".into(),
                        1 => date_str = "FQtr ".into(),
                        2 => date_str = "Full ".into(),
                        3 => date_str = "LQtr ".into(),
                        _ => {}
                    }
                }
                date_str.push_str(&self.next_ht_date);
                let row = &mut week[0];
                for (x, c) in date_str.bytes().enumerate() {
                    let pos = dayofweek * DAYWIDTH + x;
                    if pos >= row.len() {
                        row.resize(pos + 1, b' ');
                    }
                    row[pos] = c;
                }
            }
            let e = *event_type;
            let seq: [(bool, i32); 6] = [
                ((e & 4) != 0 && (e & 1) != 0, 4),
                ((e & 8) != 0 && (e & 2) != 0, 8),
                ((e & 1) != 0, 1),
                ((e & 2) != 0, 2),
                ((e & 4) != 0 && (e & 1) == 0, 4),
                ((e & 8) != 0 && (e & 2) == 0, 8),
            ];
            for (cond, kind) in seq {
                if cond {
                    self.do_one_calendar_tide(week, dayofweek, tidenumber, kind);
                    tidenumber += 1;
                }
            }
            if tidenumber > *maxline {
                *maxline = tidenumber;
            }
            *event_type = self.update_high_tide();
        }
    }

    fn do_calendar_week(&mut self, event_type: &mut i32, start: &mut i64) {
        let mut week: Vec<Vec<u8>> = vec![vec![b' '; DAYWIDTH * 7]; MAXTIDESPERDAY];
        let mut maxline = 0usize;
        for dayofweek in 0..7 {
            *start = self.increment_day(*start);
            let stop = *start;
            self.do_calendar_day(&mut week, stop, dayofweek, &mut maxline, event_type);
        }
        let mut out = String::new();
        for row in week.iter().take(maxline + 1) {
            let line: Vec<u8> = row.iter().take(DAYWIDTH * 7 - 1).copied().collect();
            out.push_str(&crate::util::latin1(&line));
            out.push('\n');
        }
        self.print(&out);
    }

    pub fn do_calendar(&mut self) {
        let ft = self.faketime.unwrap_or(0);
        let mut start = self.sunday_month(ft);
        let mut month = self.tmtime(ft).mon;
        let mut howmany = self.num_months;
        let mut highest: f32 = -1000.0;
        let mut lowest: f32 = 1000.0;
        let weekdaysv = self.weekday;
        self.weekday = 0;

        self.next_ht = (start as f64 - DAYSECONDS as f64 * 1.5) as i64;
        self.prev_ht_adj = 0;
        self.next_ht_adj = 0;
        let mut event_type = 0;
        while self.next_ht_adj < start {
            event_type = self.update_high_tide();
        }
        while self.next_ht_adj < start + 31 * DAYSECONDS {
            let adj = self.next_ht_adj;
            let level = self.time2asecondary(adj) as f32;
            if highest < level {
                highest = level;
            }
            if lowest > level {
                lowest = level;
            }
            event_type = self.update_high_tide();
        }
        let _ = event_type;

        self.do_tty_header(false);
        let moyr = strftime("%B %Y", &gmtime(start + DAYSECONDS * 15));
        let ua = self.units_abbrv.clone();
        let (lo, hi) = (lowest as f64, highest as f64);
        let line = format!(
            "{} low is {:.1}{}, high is {:.1}{}, range is {:.1}{}.\n",
            moyr,
            lo,
            ua,
            hi,
            ua,
            (highest - lowest) as f64,
            ua
        );
        self.print(&line);
        let line = format!(
            "Predicted historical low is {:.1}{}, high is {:.1}{}, range is {:.1}{}.\n",
            self.absmin,
            ua,
            self.absmax,
            ua,
            self.absmax - self.absmin,
            ua
        );
        self.print(&line);

        loop {
            self.print("\n  Sunday     Monday    Tuesday   Wednesday   Thursday   Friday     Saturday\n");
            self.next_ht = (start as f64 - DAYSECONDS as f64 * 1.5) as i64;
            self.prev_ht_adj = 0;
            self.next_ht_adj = 0;
            let mut event_type = 0;
            while self.next_ht_adj < start {
                event_type = self.update_high_tide();
            }
            loop {
                self.print("\n");
                self.do_calendar_week(&mut event_type, &mut start);
                if self.tmtime(start).mon == (month + 1) % 12 {
                    break;
                }
            }
            month = self.tmtime(start).mon;
            start = self.sunday_month(start);
            if howmany > 1 {
                self.print("\n");
            }
            howmany -= 1;
            if howmany <= 0 {
                break;
            }
        }
        self.weekday = weekdaysv;
    }

    pub fn do_banner(&mut self) {
        if self.text < 1 {
            self.text = 21;
        }
        let ft = self.faketime.unwrap_or(0);
        let mut curtime = ft;
        self.next_ht = ft;
        self.do_tty_header(false);
        self.happy_new_year(crate::timeutil::year_of(ft));
        let mut markchar: i32 = 0;
        let mut middlechar: i32 = 0;
        let mut mllwchar: i32 = 0;
        if self.mark != 0 {
            markchar = (BANNERWIDTH as f64 * (((self.marklev - self.fakedatum) / self.fakeamplitude) * 0.5 + 0.5)) as i32
                + BANNERSTART;
            if !(BANNERSTART..=78).contains(&markchar) {
                self.mark = 0;
            }
        } else if self.iscurrent {
            markchar = (BANNERWIDTH as f64 * (((-self.fakedatum) / self.fakeamplitude) * 0.5 + 0.5)) as i32 + BANNERSTART;
            markchar = markchar.clamp(BANNERSTART, 78);
        }
        if self.middle != 0 {
            middlechar = BANNERWIDTH / 2 + BANNERSTART;
        }
        if self.mllw != 0 {
            mllwchar = (BANNERWIDTH as f64 * (((-self.fakedatum) / self.fakeamplitude) * 0.5 + 0.5)) as i32 + BANNERSTART;
            if !(BANNERSTART..=78).contains(&mllwchar) {
                self.mllw = 0;
            }
        }
        let mut event_type = self.update_high_tide();
        for _ in 0..self.text {
            let tm = self.tmtime(curtime);
            let btime = strftime_n("%H%M", &tm, 5);
            let bdate = strftime_n("%m-%d", &tm, 6);
            let mut b = (BANNERWIDTH as f64 * (self.time2secondary(curtime) * 0.5 + 0.5)) as i32 + BANNERSTART;
            b = b.clamp(BANNERSTART, 78);
            let mut buf: Vec<u8> = vec![b' '; 79];
            let head = format!("{bdate} {btime} ");
            for (i, c) in head.bytes().enumerate().take(79) {
                buf[i] = c;
            }
            if head.len() < BANNERSTART as usize {
                buf[head.len()] = 0;
            }
            for c in buf.iter_mut().take(79).skip(BANNERSTART as usize) {
                *c = b' ';
            }
            if self.linegraph != 0 {
                buf[b as usize] = b'*';
            } else if self.iscurrent {
                buf[markchar as usize] = b'|';
                if b < markchar {
                    for c in b..markchar {
                        buf[c as usize] = b'*';
                    }
                } else {
                    for c in markchar + 1..=b {
                        buf[c as usize] = b'*';
                    }
                }
            } else {
                for c in BANNERSTART..=b {
                    buf[c as usize] = b'*';
                }
            }
            if self.mark != 0 {
                buf[markchar as usize] = b'|';
            }
            if self.middle != 0 {
                buf[middlechar as usize] = b'|';
            }
            if self.mllw != 0 {
                buf[mllwchar as usize] = b'|';
            }
            if curtime + (self.tstep >> 1) >= self.next_ht_adj {
                let nh = self.next_ht;
                let level = self.time2atide(nh);
                let level = if event_type & 1 != 0 {
                    self.ltleveloff + self.llevelmult * level
                } else if event_type & 2 != 0 {
                    self.htleveloff + self.hlevelmult * level
                } else {
                    level
                };
                let tbuf = format!("{} {:.2}", self.next_ht_text, level);
                for (i, c) in tbuf.bytes().enumerate() {
                    let pos = BANNERSTART as usize + 1 + i;
                    if pos < buf.len() {
                        buf[pos] = c;
                    }
                }
                while curtime + (self.tstep >> 1) >= self.next_ht_adj {
                    event_type = self.update_high_tide();
                }
            }
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let line = format!("{}\n", crate::util::latin1(&buf[..end]));
            self.print(&line);
            curtime += self.tstep;
        }
    }

    pub fn do_stats(&mut self, time1: i64, time2: i64) {
        let (start, end) = if time1 < time2 { (time1, time2) } else { (time2, time1) };
        let progress: i64 = if end != start { (end - start) / 20 } else { 1 };
        let progress = progress.max(1);
        let mut mean = 0.0;
        let mut maximum = start;
        let mut minimum = start;
        let mut mintide = 0.0;
        let mut maxtide = 0.0;
        let mut looper = start;
        while looper <= end {
            let ct = self.time2atide(looper);
            if looper == start {
                mintide = ct;
                maxtide = ct;
            } else {
                if ct < mintide {
                    minimum = looper;
                    mintide = ct;
                }
                if ct > maxtide {
                    maximum = looper;
                    maxtide = ct;
                }
            }
            mean += ct;
            if (looper - start) % progress < 60 {
                let line = format!("{}% done\r", ((looper - start) / progress) * 5);
                self.print(&line);
            }
            looper += 60;
        }
        mean /= ((end - start) as f64 / 60.0) + 1.0;
        self.print("\n\n");
        self.do_tty_header(false);
        let ts = |c: &mut Ctx, t: i64| {
            let tm = c.tmtime(t);
            c.do_long_timestamp(&tm)
        };
        let s1 = ts(self, start);
        let s2 = ts(self, end);
        let smin = ts(self, minimum);
        let smax = ts(self, maximum);
        let mut out = format!("Stats from {s1} to {s2}\n");
        if self.iscurrent {
            out.push_str(&format!("Maximum ebb current was {} at {}\n", c_printf_g_f(mintide), smin));
            out.push_str(&format!("Maximum flood current was {} at {}\n", c_printf_g_f(maxtide), smax));
            out.push_str(&format!("Mean permanent current was {}\n", c_printf_g_f(mean)));
        } else {
            out.push_str(&format!("Minimum tide level was {} at {}\n", c_printf_g_f(mintide), smin));
            out.push_str(&format!("Maximum tide level was {} at {}\n", c_printf_g_f(maxtide), smax));
            out.push_str(&format!("Mean tide level was {}\n", c_printf_g_f(mean)));
        }
        self.print(&out);
    }

    pub fn do_raw(&mut self, time1: i64, time2: i64, step: i64) {
        let (mut start, end) = if time1 < time2 { (time1, time2) } else { (time2, time1) };
        let step = step.max(1);
        let mut out = String::new();
        while start <= end {
            out.push_str(&format!("{} {:.6}\n", start, self.time2asecondary(start)));
            start += step;
        }
        self.print(&out);
    }

    pub fn tide2ascii(&mut self) {
        let mut map = vec![b' '; TEXTWIDTH * TEXTHEIGHT];
        let set = |map: &mut Vec<u8>, x: i64, y: i64, c: u8| {
            if x < 0 || y < 0 || x >= TEXTWIDTH as i64 || y >= TEXTHEIGHT as i64 {
                return;
            }
            map[y as usize * TEXTWIDTH + x as usize] = c;
        };
        let get = |map: &Vec<u8>, x: i64, y: i64| -> u8 {
            if x < 0 || y < 0 || x >= TEXTWIDTH as i64 || y >= TEXTHEIGHT as i64 {
                return 0;
            }
            map[y as usize * TEXTWIDTH + x as usize]
        };
        let tide2wl = |tide: f64| TTEXTHEIGHT as f64 * (-tide) * 0.5 + TTEXTHEIGHT as f64 * 0.5;
        let wl2tide = |y: i32| -2.0 * (y as f64 - TTEXTHEIGHT as f64 * 0.5) / TTEXTHEIGHT as f64;

        let start = self.faketime.unwrap_or(0);
        let this_time = crate::util::now();
        self.do_tty_header(false);
        self.happy_new_year(crate::timeutil::year_of(start));
        let tstep = self.tstep;

        if self.lines != 0 {
            let mut day = self.prev_day(start);
            while day < start + TEXTWIDTH as i64 * tstep {
                let x = (((day - start) / tstep) as f64 + 0.5) as i64;
                for y in 0..TEXTHEIGHT as i64 {
                    set(&mut map, x, y, b'|');
                }
                day = self.increment_day(day);
            }
        }

        let midwl = (tide2wl(-self.fakedatum / self.fakeamplitude) + 0.5) as i64;
        let mut ft = start;
        for x in 0..TEXTWIDTH as i64 {
            let yy = (tide2wl(self.time2secondary(ft)) + 0.5) as i64;
            if self.linegraph != 0 {
                set(&mut map, x, yy, b'*');
            } else if self.iscurrent {
                set(&mut map, x, midwl, b'-');
                if yy < midwl {
                    let mut y = midwl - 1;
                    while y >= yy {
                        set(&mut map, x, y, b'*');
                        y -= 1;
                    }
                } else {
                    for y in midwl + 1..=yy {
                        set(&mut map, x, y, b'*');
                    }
                }
            } else {
                let mut y = TTEXTHEIGHT as i64 - 1;
                while y >= yy {
                    set(&mut map, x, y, b'*');
                    y -= 1;
                }
            }
            ft += tstep;
        }
        self.faketime = Some(ft);

        if self.mark != 0 {
            let y = (tide2wl((self.marklev - self.fakedatum) / self.fakeamplitude) + 0.5) as i64;
            for x in 0..TEXTWIDTH as i64 {
                if get(&map, x, y) == b'*' || self.iscurrent {
                    set(&mut map, x, y, b'-');
                }
            }
        }
        if self.middle != 0 {
            let y = (tide2wl(0.0) + 0.5) as i64;
            for x in 0..TEXTWIDTH as i64 {
                if get(&map, x, y) == b'*' {
                    set(&mut map, x, y, b'-');
                }
            }
        }
        if self.mllw != 0 {
            let y = (tide2wl(-self.fakedatum / self.fakeamplitude) + 0.5) as i64;
            for x in 0..TEXTWIDTH as i64 {
                if get(&map, x, y) == b'*' {
                    set(&mut map, x, y, b'-');
                }
            }
        }
        if self.now != 0 {
            let x = (this_time - start) / tstep;
            let y = (tide2wl(self.time2secondary(this_time)) + 0.5) as i64;
            set(&mut map, x, y, b'+');
        }

        let maxoff = self.httimeoff.abs().max(self.lttimeoff.abs());
        self.next_ht = start - maxoff;
        let finish = start + TEXTWIDTH as i64 * tstep + maxoff;
        let mut event_type = self.update_high_tide();
        while self.next_ht < finish {
            let x = (((self.next_ht_adj - start) / tstep) as f64 + 0.5) as i64;
            let (yd, yt) = if event_type & 2 != 0 {
                (TTEXTHEIGHT as i64, TTEXTHEIGHT as i64 + 1)
            } else {
                (TTEXTHEIGHT as i64 + 2, TTEXTHEIGHT as i64 + 3)
            };
            for (y, text) in [(yd, self.next_ht_date.clone()), (yt, self.next_ht_text.clone())] {
                let l = text.len() as i64;
                let x0 = x - l / 2;
                for (i, c) in text.bytes().enumerate() {
                    set(&mut map, x0 + i as i64, y, c);
                }
            }
            event_type = self.update_high_tide();
        }

        let row = |map: &Vec<u8>, y: usize| -> String {
            let bytes: Vec<u8> = map[y * TEXTWIDTH..(y + 1) * TEXTWIDTH].to_vec();
            crate::util::latin1(&bytes)
        };
        let mut out = String::new();
        for y in TTEXTHEIGHT as usize..TTEXTHEIGHT as usize + 2 {
            out.push_str(&format!("[{}]\n", row(&map, y)));
        }
        for y in 0..TTEXTHEIGHT as usize {
            let mut temp = wl2tide(y as i32) * self.fakeamplitude + self.fakedatum;
            if temp <= -10.0 {
                temp = -temp;
            }
            out.push_str(&format!("[{}]{}\n", row(&map, y), fmt_fixed(temp, 1)));
        }
        for y in TTEXTHEIGHT as usize + 2..TTEXTHEIGHT as usize + 4 {
            out.push_str(&format!("[{}]\n", row(&map, y)));
        }
        self.print(&out);
    }
}
