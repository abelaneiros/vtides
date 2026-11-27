use std::fs;
use std::path::Path;

use crate::util::{c_atof_prefix, c_atoi_prefix, latin1};

#[derive(Debug, Clone, Default)]
pub struct IdxEntry {
    pub rec_num: usize,
    pub kind: char,
    pub zone: String,
    pub station_name: String,
    pub lon: f64,
    pub lat: f64,
    pub meridian: i64,
    pub ht_time_off: i64,
    pub ht_mpy: f32,
    pub ht_off: f32,
    pub lt_time_off: i64,
    pub lt_mpy: f32,
    pub lt_off: f32,
    pub sta_num: i64,
    pub tzname: Option<String>,
    pub ref_file_num: usize,
    pub reference_name: String,
    pub istcd: bool,
}

#[derive(Debug, Clone)]
pub struct HarmonicFile {
    pub rec_start: usize,
    pub name: String,
    pub is_tcd: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Index {
    pub entries: Vec<IdxEntry>,
    pub files: Vec<HarmonicFile>,
    pub regions: Vec<(String, String)>,
    pub countries: Vec<(String, String)>,
    pub states: Vec<(String, String)>,
}

fn decode(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => latin1(bytes),
    }
}

fn read_lines(path: &Path) -> Option<Vec<String>> {
    let bytes = fs::read(path).ok()?;
    let text = decode(&bytes);
    Some(text.lines().map(|l| l.trim_end_matches('\r').to_string()).collect())
}

struct Scan<'a> {
    s: &'a str,
    pos: usize,
}

impl<'a> Scan<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.s.len() && self.s.as_bytes()[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn token(&mut self) -> Option<&'a str> {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.s.len() && !self.s.as_bytes()[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos == start {
            None
        } else {
            Some(&self.s[start..self.pos])
        }
    }

    fn int(&mut self) -> Option<i64> {
        self.skip_ws();
        let rest = &self.s[self.pos..];
        let bytes = rest.as_bytes();
        let mut i = 0;
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
            i += 1;
        }
        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == digits_start {
            return None;
        }
        let v = c_atoi_prefix(&rest[..i])?;
        self.pos += i;
        Some(v)
    }

    fn float(&mut self) -> Option<f64> {
        self.skip_ws();
        let rest = &self.s[self.pos..];
        let bytes = rest.as_bytes();
        let mut i = 0;
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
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
        let v = c_atof_prefix(&rest[..i])?;
        self.pos += i;
        Some(v)
    }

    fn expect(&mut self, c: u8) -> bool {
        if self.pos < self.s.len() && self.s.as_bytes()[self.pos] == c {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn skip_char(&mut self) -> bool {
        if let Some(c) = self.s[self.pos..].chars().next() {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn rest(&self) -> &'a str {
        &self.s[self.pos..]
    }
}

fn parse_main_line(line: &str) -> Option<IdxEntry> {
    let kind = line.chars().next()?;
    let mut sc = Scan { s: line, pos: kind.len_utf8() };
    let zone = sc.token()?.to_string();
    let lon = sc.float()?;
    let lat = sc.float()?;
    sc.skip_ws();
    let neg = sc.rest().starts_with('-');
    let hr = sc.int()?;
    if !sc.expect(b':') {
        return None;
    }
    let min = sc.int()?;
    if !sc.skip_char() {
        return None;
    }
    let name = sc.rest().to_string();
    if name.is_empty() {
        return None;
    }
    let meridian = if neg || hr < 0 { hr * 60 - min.abs() } else { hr * 60 + min };
    Some(IdxEntry {
        kind,
        zone,
        lon,
        lat,
        meridian,
        station_name: name,
        ht_mpy: 1.0,
        lt_mpy: 1.0,
        ..Default::default()
    })
}

fn parse_sub_line(line: &str, e: &mut IdxEntry) -> bool {
    let mut sc = Scan { s: line, pos: 0 };
    if !sc.skip_char() {
        return false;
    }
    let (Some(htt), Some(htm), Some(hto), Some(ltt), Some(ltm), Some(lto), Some(sta)) = (
        sc.int(),
        sc.float(),
        sc.float(),
        sc.int(),
        sc.float(),
        sc.float(),
        sc.int(),
    ) else {
        return false;
    };
    e.ht_time_off = htt as i16 as i64;
    e.ht_mpy = htm as f32;
    e.ht_off = hto as f32;
    e.lt_time_off = ltt as i16 as i64;
    e.lt_mpy = ltm as f32;
    e.lt_off = lto as f32;
    e.sta_num = sta;
    let save = sc.pos;
    if let Some(r) = sc.int() {
        if sc.skip_char() && !sc.rest().is_empty() {
            e.ref_file_num = r.max(0) as usize;
            e.reference_name = sc.rest().to_string();
            return true;
        }
    }
    sc.pos = save;
    let Some(tz) = sc.token() else { return false };
    let Some(r) = sc.int() else { return false };
    if !sc.skip_char() || sc.rest().is_empty() {
        return false;
    }
    e.tzname = Some(tz.to_string());
    e.ref_file_num = r.max(0) as usize;
    e.reference_name = sc.rest().to_string();
    true
}

impl Index {
    pub fn load(index_path: &Path, user_path: Option<&Path>) -> Result<Index, String> {
        let mut lines = read_lines(index_path).ok_or_else(|| format!("cannot open {}", index_path.display()))?;
        if let Some(u) = user_path {
            if let Some(extra) = read_lines(u) {
                lines.extend(extra);
            }
        }
        let mut idx = Index::default();
        let mut xref = false;
        let mut have_index = false;
        let mut num_abv = 0;
        let mut i = 0;
        while i < lines.len() {
            let line = &lines[i];
            i += 1;
            let first = line.chars().next().unwrap_or('\0');
            if first == '#' || (first as u32) <= ' ' as u32 {
                continue;
            }
            if !have_index && !xref {
                if line.starts_with("XREF") {
                    xref = true;
                }
                continue;
            }
            if !have_index {
                if line.starts_with("*END*") {
                    if num_abv == 0 {
                        return Err("index file has no abbreviation list".into());
                    }
                    have_index = true;
                    continue;
                }
                let mut sc = Scan { s: line, pos: 0 };
                let s1 = sc.token().unwrap_or("");
                let s2 = sc.token().unwrap_or("").to_string();
                let s3 = sc.rest().trim().to_string();
                if s1.starts_with("REGION") {
                    idx.regions.push((s2, s3));
                    num_abv += 1;
                } else if s1.starts_with("COUNTRY") {
                    idx.countries.push((s2, s3));
                    num_abv += 1;
                } else if s1.starts_with("STATE") {
                    idx.states.push((s2, s3));
                    num_abv += 1;
                }
                continue;
            }
            if "TtCcIUu".contains(first) {
                let rec_num = idx.entries.len() + 1;
                let mut entry = match parse_main_line(line) {
                    Some(e) => e,
                    None => IdxEntry { kind: first, ..Default::default() },
                };
                entry.rec_num = rec_num;
                if "tcUu".contains(first) {
                    if i < lines.len() {
                        let sub = lines[i].clone();
                        i += 1;
                        parse_sub_line(&sub, &mut entry);
                    }
                } else {
                    entry.ht_time_off = 0;
                    entry.lt_time_off = 0;
                    entry.ht_mpy = 1.0;
                    entry.lt_mpy = 1.0;
                    entry.ht_off = 0.0;
                    entry.lt_off = 0.0;
                    entry.sta_num = 0;
                    entry.reference_name = entry.station_name.clone();
                    entry.ref_file_num = idx.files.iter().filter(|f| f.rec_start <= rec_num).count();
                }
                idx.entries.push(entry);
            } else if first == 'H' || first == 'B' {
                let name = if first == 'B' {
                    line.strip_prefix("Binary TCD").and_then(|r| r.split_whitespace().next())
                } else {
                    line.strip_prefix("Harmonic").and_then(|r| r.split_whitespace().next())
                };
                if let Some(name) = name {
                    let is_tcd = name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(".tcd");
                    idx.files.push(HarmonicFile { rec_start: idx.entries.len(), name: name.to_string(), is_tcd });
                }
            }
        }
        if !have_index {
            return Err("index file is incomplete".into());
        }

        let ref_files: std::collections::HashMap<String, usize> = idx
            .entries
            .iter()
            .filter(|e| "TC".contains(e.kind))
            .rev()
            .map(|e| (e.reference_name.clone(), e.ref_file_num))
            .collect();
        let files = idx.files.clone();
        for e in idx.entries.iter_mut() {
            if "tcUu".contains(e.kind) && e.ref_file_num == 0 {
                if let Some(&n) = ref_files.get(&e.reference_name) {
                    e.ref_file_num = n;
                }
            }
            e.istcd = files
                .iter()
                .rev()
                .find(|f| f.rec_start < e.rec_num)
                .map(|f| f.is_tcd)
                .unwrap_or(false);
            if !e.istcd && "Uu".contains(e.kind) && e.ref_file_num > 0 {
                e.istcd = files.get(e.ref_file_num - 1).map(|f| f.is_tcd).unwrap_or(false);
            }
        }
        Ok(idx)
    }

    pub fn file_for(&self, ref_file_num: usize) -> Option<&HarmonicFile> {
        if ref_file_num == 0 {
            None
        } else {
            self.files.get(ref_file_num - 1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_and_sub_lines() {
        let e = parse_main_line("TNAA:US:MD: -76.5783 39.2667 -5:0 Baltimore (Fort McHenry), Maryland").unwrap();
        assert_eq!(e.kind, 'T');
        assert_eq!(e.zone, "NAA:US:MD:");
        assert_eq!(e.meridian, -300);
        assert_eq!(e.station_name, "Baltimore (Fort McHenry), Maryland");

        let mut s = parse_main_line("tNAA:US:MD: -76.48 38.9833 0:0 Annapolis, Maryland (2)").unwrap();
        assert!(parse_sub_line("&-98 0.81 0 -109 0.82 0 0 America/New_York 0 Baltimore (Fort McHenry), Maryland", &mut s));
        assert_eq!(s.ht_time_off, -98);
        assert_eq!(s.lt_mpy, 0.82f32);
        assert_eq!(s.tzname.as_deref(), Some("America/New_York"));
        assert_eq!(s.reference_name, "Baltimore (Fort McHenry), Maryland");

        let mut u = parse_main_line("UNAA:US:FL: -82.6 27.7 -5:30 My place").unwrap();
        assert_eq!(u.meridian, -330);
        assert!(parse_sub_line("&10 1.00 0.0 20 1.00 0.0 0 2 St. Petersburg, Florida", &mut u));
        assert_eq!(u.ref_file_num, 2);
        assert!(u.tzname.is_none());
    }

    #[test]
    fn file_sections_and_subordinate_references() {
        let text = "# test\nXREF\nREGION NAA North America\nCOUNTRY US United States\n*END*\n\
Binary TCD data.tcd file start\n\
TNAA:US:MD: -76.5783 39.2667 -5:0 Ref One\n\
tNAA:US:MD: -76.48 38.9833 0:0 Sub One\n\
&-98 0.81 0 -109 0.82 0 0 America/New_York 0 Ref One\n\
TNAA:US:MD: -76.0 39.0 -5:0 Ref Two\n\
Harmonic legacy file start\n\
TAS:Ye:: 44.9833 12.7833 3:0 Legacy One\n";
        let dir = std::env::temp_dir().join(format!("vtides-index-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.idx");
        std::fs::write(&path, text).unwrap();
        let idx = Index::load(&path, None).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(idx.entries.len(), 4);
        assert_eq!(idx.files.len(), 2);
        let refs: Vec<(usize, bool)> = idx.entries.iter().map(|e| (e.ref_file_num, e.istcd)).collect();
        assert_eq!(refs, vec![(1, true), (1, true), (1, true), (2, false)]);
        assert_eq!(idx.file_for(1).unwrap().name, "data.tcd");
        assert_eq!(idx.entries[1].reference_name, "Ref One");
        assert_eq!(idx.regions[0], ("NAA".to_string(), "North America".to_string()));
    }
}
