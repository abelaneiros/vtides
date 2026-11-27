use std::f64::consts::PI;

use crate::state::Ctx;
use crate::timeutil::DAYSECONDS;

const DEG_IN_RADIAN: f64 = 57.2957795130823;
const HRS_IN_RADIAN: f64 = 3.819718634;
const SEC_IN_DAY: f64 = 86400.0;
const SUNRISE_ALTITUDE: f64 = -0.83;
const BEGINNING_OF_TIME: f64 = 2440587.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Sun,
    Moon,
}

fn julian2time_t(jd: f64) -> i64 {
    ((jd - BEGINNING_OF_TIME) * DAYSECONDS as f64) as i64
}

fn time_t2julian(t: i64) -> f64 {
    t as f64 / DAYSECONDS as f64 + BEGINNING_OF_TIME
}

fn atan_circ(x: f64, y: f64) -> f64 {
    let mut theta = if x == 0.0 {
        if y > 0.0 {
            PI / 2.0
        } else if y < 0.0 {
            3.0 * PI / 2.0
        } else {
            0.0
        }
    } else {
        (y / x).atan()
    };
    if x < 0.0 {
        theta += PI;
    }
    if theta < 0.0 {
        theta += 2.0 * PI;
    }
    theta
}

fn altit(dec: f64, ha: f64, lat: f64) -> f64 {
    let dec = dec / DEG_IN_RADIAN;
    let ha = ha / HRS_IN_RADIAN;
    let lat = lat / DEG_IN_RADIAN;
    DEG_IN_RADIAN * (dec.cos() * ha.cos() * lat.cos() + dec.sin() * lat.sin()).asin()
}

fn lst(jd: f64, longit: f64) -> f64 {
    let jdint = (jd as i64) as f64;
    let jdfrac = jd - jdint;
    let (jdmid, ut) = if jdfrac < 0.5 { (jdint - 0.5, jdfrac + 0.5) } else { (jdint + 0.5, jdfrac - 0.5) };
    let t = (jdmid - 2451545.0) / 36525.0;
    let mut sid_g = (24110.54841 + 8640184.812866 * t + 0.093104 * t * t - 6.2e-6 * t * t * t) / 86400.0;
    sid_g -= (sid_g as i64) as f64;
    sid_g = sid_g + 1.0027379093 * ut - longit / 24.0;
    sid_g = (sid_g - (sid_g as i64) as f64) * 24.0;
    if sid_g < 0.0 {
        sid_g += 24.0;
    }
    sid_g
}

fn lpmoon(jd: f64, lat: f64, sid: f64) -> (f64, f64) {
    let t = (jd - 2451545.0) / 36525.0;
    let s = |a: f64, b: f64| ((a + b * t) / DEG_IN_RADIAN).sin();
    let c = |a: f64, b: f64| ((a + b * t) / DEG_IN_RADIAN).cos();
    let lambda = (218.32 + 481267.883 * t + 6.29 * s(134.9, 477198.85) - 1.27 * s(259.2, -413335.38)
        + 0.66 * s(235.7, 890534.23)
        + 0.21 * s(269.9, 954397.70)
        - 0.19 * s(357.5, 35999.05)
        - 0.11 * s(186.6, 966404.05))
        / DEG_IN_RADIAN;
    let beta = (5.13 * s(93.3, 483202.03) + 0.28 * s(228.2, 960400.87) - 0.28 * s(318.3, 6003.18)
        - 0.17 * s(217.6, -407332.20))
        / DEG_IN_RADIAN;
    let pie = (0.9508 + 0.0518 * c(134.9, 477198.85) + 0.0095 * c(259.2, -413335.38) + 0.0078 * c(235.7, 890534.23)
        + 0.0028 * c(269.9, 954397.70))
        / DEG_IN_RADIAN;
    let distance = 1.0 / pie.sin();
    let l = beta.cos() * lambda.cos();
    let m = 0.9175 * beta.cos() * lambda.sin() - 0.3978 * beta.sin();
    let n = 0.3978 * beta.cos() * lambda.sin() + 0.9175 * beta.sin();
    let rad_lat = lat / DEG_IN_RADIAN;
    let rad_lst = sid / HRS_IN_RADIAN;
    let x = l * distance - rad_lat.cos() * rad_lst.cos();
    let y = m * distance - rad_lat.cos() * rad_lst.sin();
    let z = n * distance - rad_lat.sin();
    let topo = (x * x + y * y + z * z).sqrt();
    let alpha = atan_circ(x / topo, y / topo);
    let delta = (z / topo).asin();
    (alpha * HRS_IN_RADIAN, delta * DEG_IN_RADIAN)
}

fn lpsun(jd: f64) -> (f64, f64) {
    let n = jd - 2451545.0;
    let l = 280.460 + 0.9856474 * n;
    let g = (357.528 + 0.9856003 * n) / DEG_IN_RADIAN;
    let lambda = (l + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()) / DEG_IN_RADIAN;
    let epsilon = (23.439 - 0.0000004 * n) / DEG_IN_RADIAN;
    let x = lambda.cos();
    let y = epsilon.cos() * lambda.sin();
    let z = epsilon.sin() * lambda.sin();
    (atan_circ(x, y) * HRS_IN_RADIAN, z.asin() * DEG_IN_RADIAN)
}

fn body_altitude(jd: f64, lat: f64, longit: f64, body: Body) -> f64 {
    let (ra, dec) = match body {
        Body::Sun => lpsun(jd),
        Body::Moon => lpmoon(jd, lat, lst(jd, longit)),
    };
    altit(dec, lst(jd, longit) - ra, lat)
}

fn jd_sun_alt(alt: f64, jdorig: f64, lat: f64, longit: f64, body: Body) -> (f64, bool) {
    const BAD: (f64, bool) = (-1.0e10, false);
    let mut jdguess = jdorig;
    let del = 0.002;
    let convrg = 0.25 / (24.0 * 60.0);
    let mut alt2 = body_altitude(jdguess, lat, longit, body);
    jdguess += del;
    let mut alt3 = body_altitude(jdguess, lat, longit, body);
    let mut err = alt3 - alt;
    let mut deriv = (alt3 - alt2) / del;
    if deriv == 0.0 {
        return BAD;
    }
    let mut adj = -err / deriv;
    let mut i = 0;
    while adj.abs() >= convrg {
        if i == 12 {
            return BAD;
        }
        i += 1;
        jdguess += adj;
        if (jdguess - jdorig).abs() > 0.5 {
            return BAD;
        }
        alt2 = alt3;
        alt3 = body_altitude(jdguess, lat, longit, body);
        err = alt3 - alt;
        deriv = (alt3 - alt2) / adj;
        if deriv == 0.0 {
            return BAD;
        }
        adj = -err / deriv;
    }
    let jdout = jdguess;
    let before = body_altitude(jdguess - 1.0 / SEC_IN_DAY, lat, longit, body);
    (jdout, before < alt3)
}

fn flmoon(n: i64, nph: i32) -> f64 {
    let lun = n as f64 + nph as f64 / 4.0;
    let t = lun / 1236.85;
    let mut jd = 2415020.75933 + 29.53058868 * lun + 0.0001178 * t * t - 0.000000155 * t * t * t
        + 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t * t) / DEG_IN_RADIAN).sin();
    let m = (359.2242 + 29.10535608 * lun - 0.0000333 * t * t - 0.00000347 * t * t * t) / DEG_IN_RADIAN;
    let mpr = (306.0253 + 385.81691806 * lun + 0.0107306 * t * t + 0.00001236 * t * t * t) / DEG_IN_RADIAN;
    let f = (21.2964 + 390.67050646 * lun - 0.0016528 * t * t - 0.00000239 * t * t * t) / DEG_IN_RADIAN;
    if nph == 0 || nph == 2 {
        let cor = (0.1734 - 0.000393 * t) * m.sin() + 0.0021 * (2.0 * m).sin() - 0.4068 * mpr.sin()
            + 0.0161 * (2.0 * mpr).sin()
            - 0.0004 * (3.0 * mpr).sin()
            + 0.0104 * (2.0 * f).sin()
            - 0.0051 * (m + mpr).sin()
            - 0.0074 * (m - mpr).sin()
            + 0.0004 * (2.0 * f + m).sin()
            - 0.0004 * (2.0 * f - m).sin()
            - 0.0006 * (2.0 * f + mpr).sin()
            + 0.0010 * (2.0 * f - mpr).sin()
            + 0.0005 * (m + 2.0 * mpr).sin();
        jd += cor;
    } else {
        let mut cor = (0.1721 - 0.0004 * t) * m.sin() + 0.0021 * (2.0 * m).sin() - 0.6280 * mpr.sin()
            + 0.0089 * (2.0 * mpr).sin()
            - 0.0004 * (3.0 * mpr).sin()
            + 0.0079 * (2.0 * f).sin()
            - 0.0119 * (m + mpr).sin()
            - 0.0047 * (m - mpr).sin()
            + 0.0003 * (2.0 * f + m).sin()
            - 0.0004 * (2.0 * f - m).sin()
            - 0.0006 * (2.0 * f + mpr).sin()
            + 0.0021 * (2.0 * f - mpr).sin()
            + 0.0003 * (m + 2.0 * mpr).sin()
            + 0.0004 * (m - 2.0 * mpr).sin()
            - 0.0003 * (2.0 * m + mpr).sin();
        if nph == 1 {
            cor = cor + 0.0028 - 0.0004 * m.cos() + 0.0003 * mpr.cos();
        }
        if nph == 3 {
            cor = cor - 0.0028 + 0.0004 * m.cos() - 0.0003 * mpr.cos();
        }
        jd += cor;
    }
    jd
}

fn find_next_moon_phase(jd: f64, direction: i32) -> (f64, i32) {
    let dir = direction as f64;
    let jd = jd + dir / SEC_IN_DAY;
    let mut nlast = ((jd - 2415020.5) / 29.5307 - 2.0 * dir) as i64;
    let mut newjd;
    nlast += direction as i64;
    newjd = flmoon(nlast, 0);
    let mut kount = 0;
    while (direction == 1 && newjd <= jd) || (direction == -1 && newjd >= jd) {
        nlast += direction as i64;
        newjd = flmoon(nlast, 0);
        kount += 1;
        if kount > 40 {
            break;
        }
    }
    let mut phase;
    let mut nextjd;
    if direction == 1 {
        phase = 1;
        nlast -= 1;
        nextjd = flmoon(nlast, phase);
        if nextjd <= jd {
            phase += 1;
            nextjd = flmoon(nlast, phase);
            if nextjd <= jd {
                phase += 1;
                nextjd = flmoon(nlast, phase);
                if nextjd <= jd {
                    phase = 0;
                    nextjd = newjd;
                }
            }
        }
    } else {
        phase = 3;
        nextjd = flmoon(nlast, phase);
        if nextjd >= jd {
            phase -= 1;
            nextjd = flmoon(nlast, phase);
            if nextjd >= jd {
                phase -= 1;
                nextjd = flmoon(nlast, phase);
                if nextjd >= jd {
                    phase = 0;
                    nextjd = newjd;
                }
            }
        }
    }
    (nextjd, phase)
}

pub fn next_moon_phase(t: &mut i64, dir: i32) -> i32 {
    let (jd, phase) = find_next_moon_phase(time_t2julian(*t), dir);
    *t = julian2time_t(jd);
    phase
}

fn find_next_body_event(jd: f64, lat: f64, longit: f64, direction: i32, body: Body) -> (f64, bool) {
    let jdorig = jd + direction as f64 / (24.0 * 60.0);
    let inc = direction as f64 / 6.0;
    let mut looking_for = body_altitude(jdorig, lat, longit, body) < SUNRISE_ALTITUDE;
    if direction == -1 {
        looking_for = !looking_for;
    }
    let mut jdlooper = jdorig;
    for _ in 0..200 {
        let (r, is_rise) = jd_sun_alt(SUNRISE_ALTITUDE, jdlooper, lat, longit, body);
        jdlooper += inc;
        let bad = r < 0.0 || (direction == 1 && r <= jdorig) || (direction == -1 && r >= jdorig) || is_rise != looking_for;
        if !bad {
            return (r, is_rise);
        }
    }
    (jdorig, looking_for)
}

fn next_body_event(t: &mut i64, lat: f64, lon: f64, dir: i32, body: Body) -> bool {
    let (jd, rise) = find_next_body_event(time_t2julian(*t), lat, -lon / 15.0, dir, body);
    *t = julian2time_t(jd);
    rise
}

impl Ctx {
    pub fn moon_phase(&mut self, moontime: &mut i64, phase: &mut i32, nowtime: i64) -> bool {
        let mut this_phase = -1;
        let now_day = self.tmtime(nowtime).mday;
        if now_day == self.tmtime(*moontime).mday {
            this_phase = *phase;
        }
        if nowtime > *moontime {
            *phase = next_moon_phase(moontime, 1);
        }
        if now_day == self.tmtime(*moontime).mday {
            this_phase = *phase;
        }
        this_phase >= 0
    }

    pub fn s_sunrise_set(&mut self, tm: i64) -> String {
        let (lat, lon) = (self.idx.lat, self.idx.lon);
        let mut sun_time = self.prev_day(tm);
        if !next_body_event(&mut sun_time, lat, lon, 1, Body::Sun) {
            next_body_event(&mut sun_time, lat, lon, 1, Body::Sun);
        }
        let trise = sun_time;
        next_body_event(&mut sun_time, lat, lon, 1, Body::Sun);
        let tset = sun_time;
        let a = self.tmtime(trise);
        let b = self.tmtime(tset);
        format!("Sunrise {}, Sunset {}", self.do_timestamp(&a), self.do_timestamp(&b))
    }

    pub fn s_moonrise_set(&mut self, tm: i64) -> String {
        let (lat, lon) = (self.idx.lat, self.idx.lon);
        let mut moon_time = self.prev_day(tm);
        let (m1_type, m2_type) = if !next_body_event(&mut moon_time, lat, lon, 1, Body::Moon) {
            ("set", "rise")
        } else {
            ("rise", "set")
        };
        let tm1 = moon_time;
        next_body_event(&mut moon_time, lat, lon, 1, Body::Moon);
        let tm2 = moon_time;
        let a = self.tmtime(tm1);
        let b = self.tmtime(tm2);
        format!("Moon{} {}, Moon{} {}", m1_type, self.do_timestamp(&a), m2_type, self.do_timestamp(&b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_moon_july_2024() {
        let mut t = crate::timeutil::tm2gmt(2024, 6, 15, 0, 0, 0);
        let phase = next_moon_phase(&mut t, 1);
        assert_eq!(phase, 2);
        let full = crate::timeutil::tm2gmt(2024, 6, 21, 10, 17, 0);
        assert!((t - full).abs() < 600, "{t} vs {full}");
    }

    #[test]
    fn previous_phase_goes_back() {
        let start = crate::timeutil::tm2gmt(2024, 6, 15, 0, 0, 0);
        let mut t = start;
        next_moon_phase(&mut t, -1);
        assert!(t < start && start - t < 8 * 86400);
    }
}
