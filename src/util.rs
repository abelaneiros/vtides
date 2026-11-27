pub fn now() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    }
}

pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

pub fn slackcmp(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() < b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .all(|(x, y)| x.eq_ignore_ascii_case(y))
}

pub fn nojunk(s: &str) -> &str {
    s.trim_end_matches(['\n', '\r', ' '])
}

pub fn fmt_space(v: f64, width: usize, prec: usize) -> String {
    let body = if v.is_sign_negative() {
        format!("-{:.*}", prec, -v)
    } else {
        format!(" {:.*}", prec, v)
    };
    format!("{:>width$}", body, width = width)
}

pub fn fmt_fixed(v: f64, prec: usize) -> String {
    format!("{:.*}", prec, v)
}

pub fn fmt_plus(v: f64, prec: usize) -> String {
    if v.is_sign_negative() {
        format!("-{:.*}", prec, -v)
    } else {
        format!("+{:.*}", prec, v)
    }
}

pub fn fmt_zero_pad(v: f64, width: usize, prec: usize) -> String {
    if v.is_sign_negative() {
        format!("-{:0>w$.*}", prec, -v, w = width.saturating_sub(1))
    } else {
        format!("{:0>w$.*}", prec, v, w = width)
    }
}

pub fn c_atoi_prefix(s: &str) -> Option<i64> {
    let s = s.trim_start();
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    s[..i].parse().ok()
}

pub fn c_atof_prefix(s: &str) -> Option<f64> {
    let s = s.trim_start();
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return None;
    }
    let mut end = i;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_start {
            end = j;
        }
    }
    s[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn space_flag_formatting() {
        assert_eq!(fmt_space(1.23, 5, 1), "  1.2");
        assert_eq!(fmt_space(-0.1, 5, 1), " -0.1");
        assert_eq!(fmt_space(12.0, 5, 1), " 12.0");
        assert_eq!(fmt_space(-12.0, 5, 1), "-12.0");
        assert_eq!(fmt_space(123.45, 5, 1), " 123.5");
        assert_eq!(fmt_space(-0.04, 5, 1), " -0.0");
    }

    #[test]
    fn plus_and_zero_pad() {
        assert_eq!(fmt_plus(0.5, 2), "+0.50");
        assert_eq!(fmt_plus(-0.5, 2), "-0.50");
        assert_eq!(fmt_zero_pad(3.5, 10, 6), "003.500000");
        assert_eq!(fmt_zero_pad(5.25, 5, 2), "05.25");
    }

    #[test]
    fn prefix_compare() {
        assert!(slackcmp("St. Petersburg, Florida", "st. peters"));
        assert!(!slackcmp("St.", "St. Petersburg"));
    }

    #[test]
    fn c_number_prefixes() {
        assert_eq!(c_atoi_prefix("  -12abc"), Some(-12));
        assert_eq!(c_atoi_prefix("abc"), None);
        assert_eq!(c_atof_prefix("1.5x"), Some(1.5));
        assert_eq!(c_atof_prefix(".5"), Some(0.5));
        assert_eq!(c_atof_prefix("-"), None);
    }
}
