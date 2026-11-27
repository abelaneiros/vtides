use std::f64::consts::PI;

use crate::state::{barf, findunit, Ctx, UnitType, KNOWN_UNITS, TIDE_BAD_TIME};
use crate::timeutil::{year_of, year_start, HOURSECONDS};

const TIDE_TIME_PREC: i64 = 15;
const TIDE_BLEND_TIME: i64 = 3600;
const TIDE_TIME_STEP: i64 = TIDE_TIME_PREC;
const TIDE_MAX_DERIV: usize = 2;

#[derive(Clone, Copy)]
pub enum ZeroFn {
    HiOrLo,
    Mark,
}

impl Ctx {
    pub fn missing_year(&self, year: i64) -> ! {
        let last = self.first_year + self.num_epochs.min(self.num_nodes) - 1;
        barf(format!(
            "Tidelib Fatal Error:  MISSINGYEAR\n\
In order to calculate tides for a given year, the node factors and\n\
equilibrium arguments for that year must be in the harmonics file.  The\n\
harmonics file that you are using only supports the following years:\n    {} through {}, not {}",
            self.first_year, last, year
        ))
    }

    pub fn set_epoch(&mut self, year: i64) {
        if year < self.first_year || year >= self.first_year + self.num_epochs {
            eprintln!("Tidelib:  Don't have equilibrium arguments for {year}");
            self.missing_year(year);
        }
        self.epoch = year_start(year);
    }

    pub fn clamp_year(&self, year: i64) -> i64 {
        let last = self.first_year + self.num_epochs.min(self.num_nodes) - 1;
        year.clamp(self.first_year, last.max(self.first_year))
    }

    fn pick_hinc(&mut self) {
        self.hinc = if self.fakeamplitude > 30.0 {
            10
        } else if self.fakeamplitude > 15.0 {
            5
        } else if self.fakeamplitude > 8.0 {
            2
        } else {
            1
        };
    }

    fn figure_amplitude(&mut self) {
        if self.amplitude == 0.0 {
            for i in 0..self.num_nodes as usize {
                let mut year_amp = 0.0;
                for a in 0..self.num_csts {
                    year_amp += self.loc_amp[a] * self.cst_nodes[a][i];
                }
                if year_amp > self.amplitude {
                    self.amplitude = year_amp;
                }
            }
            if self.amplitude <= 0.0 {
                barf("ASSERT failure - station has no tidal amplitude");
            }
            if self.subproc == 1 {
                self.absmax = (self.datum + self.bogus_amplitude(1.0)) * self.hlevelmult + self.htleveloff;
                self.absmin = (self.datum - self.bogus_amplitude(1.0)) * self.llevelmult + self.ltleveloff;
            } else {
                self.absmax = self.datum + self.bogus_amplitude(1.0) * self.hlevelmult + self.htleveloff;
                self.absmin = self.datum - self.bogus_amplitude(1.0) * self.llevelmult + self.ltleveloff;
            }
            if self.absmax <= self.absmin {
                barf("Tidelib Fatal Error:  MAXBELOWMIN\nYour offsets are unreasonable for this data set.");
            }
            self.fakedatum = (self.absmax + self.absmin) / 2.0;
            self.fakeamplitude = (self.absmax - self.absmin) / 2.0;
            if self.fakedatum.abs() >= 100.0 || self.fakeamplitude >= 100.0 {
                eprintln!("Tidelib warning:  tidal range out of normal bounds");
            }
        }
    }

    pub fn figure_multipliers(&mut self) {
        self.figure_amplitude();
        if self.year < self.first_year || self.year >= self.first_year + self.num_nodes {
            eprintln!("Tidelib:  Don't have node factors for {}", self.year);
            self.missing_year(self.year);
        }
        let y = (self.year - self.first_year) as usize;
        for a in 0..self.num_csts {
            self.work[a] = self.loc_amp[a] * self.cst_nodes[a][y] / self.amplitude;
        }
        if self.hincmagic != 0 {
            self.pick_hinc();
        }
    }

    pub fn happy_new_year(&mut self, new_year: i64) {
        self.year = new_year;
        self.figure_multipliers();
        self.set_epoch(new_year);
    }

    fn raw_time2dt_tide(&self, t: i64, deriv: usize) -> f64 {
        let mut dt_tide = 0.0;
        let tempd = PI / 2.0 * deriv as f64;
        let y = (self.year - self.first_year) as usize;
        let dtime = ((t - self.epoch) + self.meridian) as f64;
        for a in 0..self.num_csts {
            let mut term = self.work[a]
                * (tempd + self.cst_speeds[a] * dtime + self.cst_epochs[a][y] - self.loc_epoch[a]).cos();
            for _ in 0..deriv {
                term *= self.cst_speeds[a];
            }
            dt_tide += term;
        }
        dt_tide
    }

    fn blend_weight(x: f64, deriv: usize) -> f64 {
        let x2 = x * x;
        if x2 >= 1.0 {
            return if deriv == 0 && x > 0.0 { 1.0 } else { 0.0 };
        }
        match deriv {
            0 => ((3.0 * x2 - 10.0) * x2 + 15.0) * x / 16.0 + 0.5,
            1 => ((x2 - 2.0) * x2 + 1.0) * (15.0 / 16.0),
            _ => (x2 - 1.0) * x * (15.0 / 4.0),
        }
    }

    fn blend_tide(&mut self, t: i64, deriv: usize, fy: i64, blend: f64) -> f64 {
        let mut fl = [0.0; TIDE_MAX_DERIV + 1];
        let mut fr = [0.0; TIDE_MAX_DERIV + 1];
        let mut w = [0.0; TIDE_MAX_DERIV + 1];
        let mut use_right = false;
        if self.year == fy + 1 {
            use_right = true;
        } else if self.year != fy {
            self.happy_new_year(fy);
        }
        for n in 0..=deriv {
            let v = self.raw_time2dt_tide(t, n);
            if use_right {
                fr[n] = v;
            } else {
                fl[n] = v;
            }
        }
        if !use_right {
            self.happy_new_year(fy + 1);
            use_right = true;
        } else {
            self.happy_new_year(fy);
            use_right = false;
        }
        for n in 0..=deriv {
            let v = self.raw_time2dt_tide(t, n);
            if use_right {
                fr[n] = v;
            } else {
                fl[n] = v;
            }
            w[n] = Ctx::blend_weight(blend, n);
        }
        let mut f = fl[deriv];
        let mut fact = 1.0;
        for n in 0..=deriv {
            f += fact * w[n] * (fr[deriv - n] - fl[deriv - n]);
            fact *= (deriv - n) as f64 / (n + 1) as f64 * (1.0 / TIDE_BLEND_TIME as f64);
        }
        f
    }

    pub fn time2dt_tide(&mut self, t: i64, deriv: usize) -> f64 {
        let new_year = year_of(t);
        if new_year != self.tdt_this_year {
            if new_year + 1 < self.first_year + self.num_epochs {
                self.set_epoch(new_year + 1);
                self.tdt_next_epoch = self.epoch;
            } else {
                self.tdt_next_epoch = TIDE_BAD_TIME;
            }
            self.tdt_this_year = new_year;
            self.happy_new_year(new_year);
            self.tdt_this_epoch = self.epoch;
        }
        let this_year = self.tdt_this_year;
        if t - self.tdt_this_epoch <= TIDE_BLEND_TIME && this_year > self.first_year {
            let blend = (t - self.tdt_this_epoch) as f64 / TIDE_BLEND_TIME as f64;
            return self.blend_tide(t, deriv, this_year - 1, blend);
        } else if this_year + 1 < self.first_year + self.num_epochs
            && self.tdt_next_epoch != TIDE_BAD_TIME
            && self.tdt_next_epoch - t <= TIDE_BLEND_TIME
        {
            let blend = -((self.tdt_next_epoch - t) as f64) / TIDE_BLEND_TIME as f64;
            return self.blend_tide(t, deriv, this_year, blend);
        }
        if this_year != self.year {
            self.happy_new_year(this_year);
        }
        self.raw_time2dt_tide(t, deriv)
    }

    fn dt_tide_max(&mut self, deriv: usize) -> f64 {
        if self.maxdt[deriv] <= 0.0 {
            let mut wasyear = self.year;
            if wasyear == 0 {
                wasyear = self.first_year + 1;
            }
            for myyear in self.first_year..self.first_year + self.num_epochs {
                self.year = myyear;
                self.figure_multipliers();
                let mut max = 0.0;
                for a in 0..self.num_csts {
                    max += self.work[a] * self.cst_speeds[a].powf(deriv as f64);
                }
                if max > self.maxdt[deriv] {
                    self.maxdt[deriv] = max;
                }
            }
            self.maxdt[deriv] *= 1.1;
            self.happy_new_year(wasyear);
        }
        self.maxdt[deriv]
    }

    fn time2dt_atide(&mut self, t: i64, deriv: usize) -> f64 {
        let v = self.time2dt_tide(t, deriv);
        let mut tide = self.bogus_amplitude(v);
        if deriv == 0 {
            tide += self.datum;
        }
        tide
    }

    fn eval(&mut self, f: ZeroFn, t: i64, deriv: usize) -> f64 {
        match f {
            ZeroFn::HiOrLo => self.time2dt_tide(t, deriv + 1),
            ZeroFn::Mark => {
                let mut fval = self.time2dt_atide(t, deriv);
                if deriv == 0 {
                    fval -= self.marklev;
                }
                fval
            }
        }
    }

    fn find_zero(&mut self, t1: i64, t2: i64, f: ZeroFn) -> i64 {
        let mut tl = t1;
        let mut tr = t2;
        let mut fl = self.eval(f, tl, 0);
        let mut fr = self.eval(f, tr, 0);
        let mut scale = 1.0;
        let mut t: i64 = 0;
        let mut fp = 0.0;
        let mut ft = 1.0;
        let mut f_thresh = 0.0;
        if fl > 0.0 {
            scale = -1.0;
            fl = -fl;
            fr = -fr;
        }
        while tr - tl > TIDE_TIME_PREC {
            let mut dt: i64;
            let outside = if ft > 0.0 {
                fp <= ft / (t - tl) as f64
            } else {
                fp <= -ft / (tr - t) as f64
            };
            if ft.abs() > f_thresh || outside {
                dt = 0;
            } else {
                dt = (-ft / fp + 0.5).floor() as i64;
                if dt.abs() < TIDE_TIME_PREC {
                    dt = if ft < 0.0 { TIDE_TIME_PREC } else { -TIDE_TIME_PREC };
                }
                t += dt;
                if t >= tr || t <= tl {
                    dt = 0;
                }
                f_thresh = ft.abs() / 2.0;
            }
            if dt == 0 {
                t = tl + (tr - tl) / 2;
                f_thresh = if fr > -fl { fr } else { -fl };
            }
            ft = scale * self.eval(f, t, 0);
            if ft == 0.0 {
                return t;
            } else if ft > 0.0 {
                tr = t;
                fr = ft;
            } else {
                tl = t;
                fl = ft;
            }
            fp = scale * self.eval(f, t, 1);
        }
        tr
    }

    fn next_zero(&mut self, t: i64, f: ZeroFn, max_fp: f64, max_fpp: f64) -> (i64, bool) {
        let mut t_left = t;
        let mut f_left;
        loop {
            f_left = self.eval(f, t_left, 0);
            if f_left != 0.0 {
                break;
            }
            t_left += TIDE_TIME_PREC;
        }
        let rising = f_left < 0.0;
        let mut scale = 1.0;
        if !rising {
            scale = -1.0;
            f_left = -f_left;
        }
        loop {
            let step1 = (f_left.abs() / max_fp) as i64;
            let df_left = scale * self.eval(f, t_left, 1);
            let step2 = (df_left.abs() / max_fpp) as i64;
            let mut step = if df_left < 0.0 { step1 + step2 } else { step1.max(step2) };
            if step < TIDE_TIME_STEP {
                step = TIDE_TIME_STEP;
            }
            let mut t_right = t_left + step;
            let mut f_right;
            loop {
                f_right = scale * self.eval(f, t_right, 0);
                if f_right != 0.0 {
                    break;
                }
                t_right += TIDE_TIME_PREC;
            }
            if f_right > 0.0 {
                return (self.find_zero(t_left, t_right, f), rising);
            }
            t_left = t_right;
            f_left = f_right;
        }
    }

    fn next_high_or_low_tide(&mut self, t: i64) -> (i64, bool) {
        let m2 = self.dt_tide_max(2);
        let m3 = self.dt_tide_max(3);
        let (thilo, rising) = self.next_zero(t, ZeroFn::HiOrLo, m2, m3);
        (thilo, !rising)
    }

    fn find_mark_crossing(&mut self, t1: i64, t2: i64) -> (i64, bool) {
        let mut f1 = self.eval(ZeroFn::Mark, t1, 0);
        let mut f2 = self.eval(ZeroFn::Mark, t2, 0);
        let rising = f1 < 0.0 || f2 > 0.0;
        if !rising {
            f1 = -f1;
            f2 = -f2;
        }
        if f1 == 0.0 {
            return (t1, rising);
        } else if f2 == 0.0 {
            return (t2, rising);
        }
        if f1 < 0.0 && f2 > 0.0 {
            (self.find_zero(t1, t2, ZeroFn::Mark), rising)
        } else {
            (TIDE_BAD_TIME, rising)
        }
    }

    pub fn next_big_event(&mut self, tm: &mut i64) -> i32 {
        let t_entry = *tm;
        let mut stat = 0;
        let t_hilo;
        if *tm == self.nbe_last_tm {
            t_hilo = self.nbe_cache_hilo;
        } else {
            let (h, is_high) = self.next_high_or_low_tide(*tm);
            t_hilo = h;
            self.nbe_is_high = is_high;
            let text = self.text != 0;
            let graph = self.graphmode != 0;
            if self.mark != 0 && ((text && !graph) || (!text && graph) || self.ps != 0) {
                let (t_mark, is_rising) = self.find_mark_crossing(*tm, t_hilo);
                if t_mark != TIDE_BAD_TIME {
                    self.nbe_cache_hilo = t_hilo;
                    *tm = t_mark;
                    self.nbe_last_tm = t_mark;
                    stat = if is_rising { 0x08 } else { 0x04 };
                    let (t_beg, t_end) = if is_rising {
                        (t_entry + self.lttimeoff, t_hilo + self.httimeoff)
                    } else {
                        (t_entry + self.httimeoff, t_hilo + self.lttimeoff)
                    };
                    self.mark_time_adj = ((t_mark - t_entry) as f64 / (t_hilo - t_entry) as f64
                        * (t_end - t_beg) as f64
                        + t_beg as f64) as i64;
                    if t_mark < t_hilo {
                        return stat;
                    }
                }
            }
        }
        self.nbe_last_tm = TIDE_BAD_TIME;
        *tm = t_hilo;
        stat | if self.nbe_is_high { 0x02 } else { 0x01 }
    }

    pub fn time2tide(&mut self, t: i64) -> f64 {
        self.time2dt_tide(t, 0)
    }

    pub fn time2atide(&mut self, t: i64) -> f64 {
        self.time2dt_atide(t, 0)
    }

    fn time2mean(&mut self, t: i64) -> f64 {
        let new_year = year_of(t);
        if new_year != self.year {
            self.happy_new_year(new_year);
        }
        let y = (self.year - self.first_year) as usize;
        let dtime = ((t - self.epoch) + self.meridian) as f64;
        let mut tide = 0.0;
        for a in 0..self.num_csts {
            if self.cst_speeds[a] < 6e-6 {
                tide += self.work[a] * (self.cst_speeds[a] * dtime + self.cst_epochs[a][y] - self.loc_epoch[a]).cos();
            }
        }
        tide
    }

    pub fn time2asecondary(&mut self, t: i64) -> f64 {
        if !self.have_offsets {
            return self.time2atide(t);
        }
        const MGH_INTERVALWIDTH: i64 = 12;
        const STRETCHFACTOR: i64 = 3;
        const MAXINTERVAL: i64 = MGH_INTERVALWIDTH * STRETCHFACTOR * HOURSECONDS;
        {
            let tth = t - self.httimeoff;
            let ttl = t - self.lttimeoff;
            let big_t = t - (self.httimeoff + self.lttimeoff) / 2;
            let mut interval = 0;
            let (tlr, thr) = (self.sec_tlr, self.sec_thr);
            let mut have_tide: i64 =
                if (tlr <= ttl && tth <= thr) || ((tlr >= ttl && tth >= thr) && !self.sec_badflag) { 3 } else { 0 };
            while self.subproc > 0 && !self.sec_badflag && have_tide < 3 && interval < MAXINTERVAL {
                have_tide = -1000;
                interval += HOURSECONDS * MGH_INTERVALWIDTH;
                let mut tt = big_t - interval;
                while tt < big_t + interval && have_tide < 3 {
                    let event_type = self.next_big_event(&mut tt);
                    let tl = self.time2tide(tt);
                    if event_type & 2 != 0 {
                        self.sec_thr = tt;
                        self.sec_hhr = tl;
                        if tt <= tth {
                            have_tide = 2;
                        } else {
                            have_tide += 2;
                        }
                    } else if event_type & 1 != 0 {
                        self.sec_tlr = tt;
                        self.sec_hlr = tl;
                        if tt <= ttl {
                            have_tide = 1;
                        } else {
                            have_tide += 1;
                        }
                    }
                }
            }
            if self.subproc > 0 && !self.sec_badflag {
                let (thr, tlr) = (self.sec_thr, self.sec_tlr);
                let mut tsr = 0.0;
                if have_tide == 3 {
                    tsr = (t - (thr + self.httimeoff)) as f64 / ((tlr + self.lttimeoff) - (thr + self.httimeoff)) as f64;
                }
                if have_tide != 3 || tsr < 0.0 || tsr > 1.0 || tsr.is_nan() {
                    self.sec_badflag = true;
                    eprintln!(
                        "Tidelib WARNING:  Discontinuity in straddle tide.\n\
Reverting to FAST subordinate processing mode (-subproc 0)."
                    );
                    return 0.0;
                }
                self.sec_hm = (self.sec_hhr + self.sec_hlr) * 0.5;
                let tr = (thr as f64 + tsr * (tlr - thr) as f64) as i64;
                let mut hi = self.time2tide(tr);
                let s = hi - self.sec_hm;
                let magicnum = if s > 0.0 {
                    0.5 * s / (self.sec_hhr - self.sec_hm).abs()
                } else {
                    0.5 * s / (self.sec_hlr - self.sec_hm).abs()
                };
                hi = self.bogus_amplitude(hi) + if self.subproc == 1 { self.datum } else { 0.0 };
                let (rh, hh, rl, hl) = (self.hlevelmult, self.htleveloff, self.llevelmult, self.ltleveloff);
                let hs = hi * ((rh + rl) / 2.0 + (rh - rl) * magicnum) + (hh + hl) / 2.0 + (hh - hl) * magicnum;
                return hs + if self.subproc == 1 { 0.0 } else { self.datum };
            }
        }
        const INTERVALWIDTH: i64 = 15;
        let interval = HOURSECONDS * INTERVALWIDTH;
        let mut big_t = t - (self.httimeoff + self.lttimeoff) / 2;
        let z = self.time2mean(big_t);
        let s = self.time2tide(big_t) - z;
        let difflow = (big_t - self.sec_lowtime).abs();
        let diffhigh = (big_t - self.sec_hightime).abs();
        let badlowflag = difflow > interval * STRETCHFACTOR;
        if badlowflag || (difflow > interval && s > 0.0) {
            let mut tt = big_t - interval;
            self.next_big_event(&mut tt);
            self.sec_lowlvl = self.time2tide(tt);
            self.sec_lowtime = tt;
            while tt < big_t + interval {
                self.next_big_event(&mut tt);
                let tl = self.time2tide(tt);
                if tl < self.sec_lowlvl && tt < big_t + interval {
                    self.sec_lowlvl = tl;
                    self.sec_lowtime = tt;
                }
            }
        }
        let badhighflag = diffhigh > interval * STRETCHFACTOR;
        if badhighflag || (diffhigh > interval && s < 0.0) {
            let mut tt = big_t - interval;
            self.next_big_event(&mut tt);
            self.sec_highlvl = self.time2tide(tt);
            self.sec_hightime = tt;
            while tt < big_t + interval {
                self.next_big_event(&mut tt);
                let tl = self.time2tide(tt);
                if tl > self.sec_highlvl && tt < big_t + interval {
                    self.sec_highlvl = tl;
                    self.sec_hightime = tt;
                }
            }
        }
        let magicnum = if s > 0.0 {
            0.5 * s / (self.sec_highlvl - z).abs()
        } else {
            0.5 * s / (self.sec_lowlvl - z).abs()
        };
        big_t = (big_t as f64 - magicnum * (self.httimeoff - self.lttimeoff) as f64) as i64;
        let mut hi = self.time2tide(big_t);
        hi = self.bogus_amplitude(hi) + self.datum;
        let (rh, hh, rl, hl) = (self.hlevelmult, self.htleveloff, self.llevelmult, self.ltleveloff);
        hi * ((rh + rl) / 2.0 + (rh - rl) * magicnum) + (hh + hl) / 2.0 + (hh - hl) * magicnum
    }

    pub fn time2secondary(&mut self, t: i64) -> f64 {
        if !self.have_offsets {
            return self.time2tide(t);
        }
        (self.time2asecondary(t) - self.fakedatum) / self.fakeamplitude
    }

    pub fn update_high_tide(&mut self) -> i32 {
        let marksav = self.mark;
        let marklevsav = self.marklev;
        if self.mark != 0 && self.have_offsets {
            self.mark = 0;
            if self.uht_t_mark_last != self.next_ht {
                let mut t_m1 = self.next_ht;
                let mut t_m2 = self.next_ht;
                self.next_big_event(&mut t_m2);
                let l_m1 = self.time2atide(t_m1);
                let l_m2 = self.time2atide(t_m2);
                if l_m1 > l_m2 {
                    t_m1 += self.httimeoff;
                    t_m2 += self.lttimeoff;
                } else {
                    t_m1 += self.lttimeoff;
                    t_m2 += self.httimeoff;
                }
                let lf_m1 = self.time2asecondary(t_m1);
                let lf_m2 = self.time2asecondary(t_m2);
                if (lf_m1 < self.marklev && lf_m2 > self.marklev) || (lf_m1 > self.marklev && lf_m2 < self.marklev) {
                    self.marklev = (self.marklev - lf_m1) / (lf_m2 - lf_m1) * (l_m2 - l_m1) + l_m1;
                    self.mark = 1;
                }
            }
        }
        self.prev_ht = self.next_ht;
        self.prev_ht_adj = self.next_ht_adj;
        let mut nh = self.next_ht;
        let event_type = self.next_big_event(&mut nh);
        self.next_ht = nh;
        let use_ht = (event_type & 2) != 0
            || self.graphmode != 0
            || self.text != 0
            || self.ps != 0
            || self.banner != 0;
        if event_type & 2 != 0 {
            self.next_ht_adj = self.next_ht + self.httimeoff;
            self.next_ht_amplitude = self.time2asecondary(self.next_ht_adj);
        } else if event_type & 1 != 0 {
            self.next_ht_adj = self.next_ht + self.lttimeoff;
            self.next_lt_amplitude = self.time2asecondary(self.next_ht_adj);
        } else {
            let nearest = 9999.0;
            let mut t_mark_time = self.mark_time_adj;
            let entry_mark_time = self.mark_time_adj;
            let mut t_nearest = 0;
            let mut nearest_v = nearest;
            let mut t_adj: i64 = if event_type & 8 != 0 { 60 } else { -60 };
            let first = self.time2asecondary(t_mark_time);
            let mut dir = marklevsav > first;
            let mut delta;
            loop {
                let t_mark_lev = self.time2asecondary(t_mark_time);
                delta = if (t_mark_lev - marklevsav).abs() >= 0.005 { 1.0 } else { 0.0 };
                if !(delta != 0.0 && (t_mark_time - entry_mark_time).abs() < HOURSECONDS) {
                    break;
                }
                if f64::abs(delta) < nearest_v {
                    nearest_v = delta;
                    t_nearest = t_mark_time;
                }
                if dir != (marklevsav > t_mark_lev) {
                    t_adj /= 2;
                    if t_adj.abs() < 2 {
                        break;
                    }
                    dir = !dir;
                }
                t_mark_time += if marklevsav > t_mark_lev { t_adj } else { -t_adj };
            }
            self.next_ht_adj = if f64::abs(delta) > nearest_v { t_nearest } else { t_mark_time };
            self.uht_t_mark_last = self.next_ht;
        }
        let tm = self.tmtime(self.next_ht_adj);
        let ts = self.do_timestamp(&tm);
        let ds = self.do_datestamp(&tm);
        if use_ht {
            self.next_ht_text = ts;
            self.next_ht_date = ds;
        } else {
            self.next_lt_text = ts;
            self.next_lt_date = ds;
        }
        self.marklev = marklevsav;
        self.mark = marksav;
        event_type
    }

    pub fn fudge_constituents(&mut self) {
        let youwant = self.youwant.clone();
        if self.httimeoff != 0
            || self.htleveloff != 0.0
            || self.hlevelmult != 1.0
            || self.lttimeoff != 0
            || self.ltleveloff != 0.0
            || self.llevelmult != 1.0
        {
            self.location.push_str(" + Corrections:");
        }
        if self.httimeoff != 0 || self.htleveloff != 0.0 || self.hlevelmult != 1.0 {
            self.location.push_str(" High(");
            if self.httimeoff != 0 {
                let s = crate::timelib::seconds2hhmm(self.httimeoff);
                self.location.push_str(&s);
            }
            if self.hlevelmult != 1.0 {
                self.location.push_str(&format!(" *{:.2}", self.hlevelmult));
            }
            if self.htleveloff != 0.0 {
                self.location.push_str(&format!(" {}", crate::util::fmt_plus(self.htleveloff, 2)));
            }
            self.location.push(')');
        }
        if self.lttimeoff != 0 || self.ltleveloff != 0.0 || self.llevelmult != 1.0 {
            self.location.push_str(" Low(");
            if self.lttimeoff != 0 {
                let s = crate::timelib::seconds2hhmm(self.lttimeoff);
                self.location.push_str(&s);
            }
            if self.llevelmult != 1.0 {
                self.location.push_str(&format!(" *{:.2}", self.llevelmult));
            }
            if self.ltleveloff != 0.0 {
                self.location.push_str(&format!(" {}", crate::util::fmt_plus(self.ltleveloff, 2)));
            }
            self.location.push(')');
        }
        if self.httimeoff == self.lttimeoff && self.httimeoff != 0 {
            for a in 0..self.num_csts {
                self.loc_epoch[a] += self.cst_speeds[a] * self.httimeoff as f64;
            }
            self.httimeoff = 0;
            self.lttimeoff = 0;
        }
        if let Some(want) = youwant {
            if let (Some(have), Some(w)) = (findunit(&self.units), findunit(&want)) {
                if have != w && KNOWN_UNITS[have].kind == KNOWN_UNITS[w].kind {
                    let mult = KNOWN_UNITS[have].conv_factor / KNOWN_UNITS[w].conv_factor;
                    for a in 0..self.num_csts {
                        self.loc_amp[a] *= mult;
                    }
                    self.datum *= mult;
                    self.units = KNOWN_UNITS[w].name.to_string();
                    self.units_abbrv = KNOWN_UNITS[w].abbrv.to_string();
                }
            }
        }
        if !self.iscurrent && self.units_abbrv != "ft" {
            if let (Some(have), Some(w)) = (findunit("ft"), findunit(&self.units)) {
                if have != w && KNOWN_UNITS[have].kind == KNOWN_UNITS[w].kind {
                    let mult = KNOWN_UNITS[have].conv_factor / KNOWN_UNITS[w].conv_factor;
                    self.htleveloff *= mult;
                    self.ltleveloff *= mult;
                }
            }
        }
        self.have_bogus = findunit(&self.loadunits).map(|u| KNOWN_UNITS[u].kind == UnitType::Bogus).unwrap_or(false);
        if self.have_bogus {
            self.htleveloff *= self.htleveloff;
            self.ltleveloff *= self.ltleveloff;
            if self.convert_bogus != 0 {
                if let Some(k) = findunit("knots") {
                    self.units = KNOWN_UNITS[k].name.to_string();
                    self.units_abbrv = KNOWN_UNITS[k].abbrv.to_string();
                }
            }
        }
        if self.htleveloff == self.ltleveloff && self.htleveloff != 0.0 {
            self.datum += self.htleveloff;
            self.htleveloff = 0.0;
            self.ltleveloff = 0.0;
        }
        if self.hlevelmult == self.llevelmult && self.hlevelmult != 1.0 {
            for a in 0..self.num_csts {
                self.loc_amp[a] *= self.hlevelmult;
            }
            self.datum *= self.hlevelmult;
            self.hlevelmult = 1.0;
            self.llevelmult = 1.0;
        }
        if self.httimeoff != 0
            || self.lttimeoff != 0
            || self.htleveloff != 0.0
            || self.ltleveloff != 0.0
            || self.hlevelmult != 1.0
            || self.llevelmult != 1.0
        {
            self.have_offsets = true;
        }
    }

    pub fn check_epoch(&mut self) {
        let final_year = self.first_year + self.num_epochs - 1;
        let checkyear = self.checkyear;
        if checkyear < self.first_year || checkyear > final_year {
            eprintln!("Tidelib:  Don't have equilibrium arguments for {checkyear}");
            self.missing_year(checkyear);
        }
        let mut prev_epoch = 0;
        let mut next_epoch = 0;
        if checkyear != self.first_year {
            self.year = checkyear - 1;
            self.set_epoch(self.year);
            prev_epoch = self.epoch;
        }
        if checkyear != final_year {
            self.year = checkyear + 1;
            self.set_epoch(self.year);
            next_epoch = self.epoch;
        }
        self.year = checkyear;
        self.set_epoch(checkyear);
        let epoch = self.epoch;
        let two_pi = 2.0 * PI;
        let fy = self.first_year;
        let mut out = String::from("#  Stored  Inferred  Error\n");
        for a in 0..self.num_csts {
            let sp = self.cst_speeds[a];
            let ep = &self.cst_epochs[a];
            let mut inferred = if checkyear == fy {
                (sp * (-(next_epoch - epoch)) as f64 + ep[1]) % two_pi
            } else if checkyear == final_year {
                (sp * (epoch - prev_epoch) as f64 + ep[(final_year - 1 - fy) as usize]) % two_pi
            } else {
                let mut t1 = (sp * (-(next_epoch - epoch)) as f64 + ep[(checkyear + 1 - fy) as usize]) % two_pi;
                let mut t2 = (sp * (epoch - prev_epoch) as f64 + ep[(checkyear - 1 - fy) as usize]) % two_pi;
                if t1 < 0.0 {
                    t1 += two_pi;
                }
                if t2 < 0.0 {
                    t2 += two_pi;
                }
                let mut inf = (t1 + t2) / 2.0;
                if (inf - t1).abs() > PI / 2.0 || (inf - t2).abs() > PI / 2.0 {
                    inf = (inf + PI) % two_pi;
                }
                inf
            };
            let stored = ep[(checkyear - fy) as usize];
            if inferred < 0.0 {
                inferred += two_pi;
            }
            let mut error = (stored - inferred).abs();
            if (stored + two_pi - inferred).abs() < error {
                error = (stored + two_pi - inferred).abs();
            }
            if (stored - inferred - two_pi).abs() < error {
                error = (stored - inferred - two_pi).abs();
            }
            out.push_str(&format!(
                "{}  {}  {}  {:.6}\n",
                a,
                crate::util::fmt_zero_pad(stored, 10, 6),
                crate::util::fmt_zero_pad(inferred, 10, 6),
                error
            ));
        }
        self.print(&out);
    }
}
