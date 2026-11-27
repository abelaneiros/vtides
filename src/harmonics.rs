use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use crate::state::{barf, findunit, Ctx, KNOWN_UNITS};
use crate::tcd::Tcd;
use crate::util::{latin1, nojunk, slackcmp};

pub struct LegacyFile {
    pub speeds: Vec<f64>,
    pub first_year: i64,
    pub epochs: Vec<Vec<f64>>,
    pub nodes: Vec<Vec<f64>>,
    pub body: Vec<String>,
}

pub struct LegacyStation {
    pub name: String,
    pub meridian_line: String,
    pub datum_line: String,
    pub constituents: Vec<(f64, f64)>,
}

impl LegacyFile {
    pub fn station_at(&self, i: usize) -> Result<LegacyStation, String> {
        let eof = || "Unexpected end of harmonics file".to_string();
        let name = nojunk(&self.body[i]).to_string();
        let meridian_line = self.body.get(i + 1).ok_or_else(eof)?.clone();
        let datum_line = self.body.get(i + 2).ok_or_else(eof)?.clone();
        let mut constituents = Vec::with_capacity(self.speeds.len());
        for a in 0..self.speeds.len() {
            let l = self.body.get(i + 3 + a).ok_or_else(eof)?;
            let mut t = l.split_whitespace().skip(1);
            let amp = t.next().and_then(crate::util::c_atof_prefix);
            let ep = t.next().and_then(crate::util::c_atof_prefix);
            match (amp, ep) {
                (Some(amp), Some(ep)) => constituents.push((amp, ep)),
                _ => return Err(format!("Location = {name}\nASSERT failure - bad constituent line '{l}'")),
            }
        }
        Ok(LegacyStation { name, meridian_line, datum_line, constituents })
    }

    pub fn list(&self, curonly: bool, list: i32) -> String {
        let n = self.speeds.len();
        let mut out = String::new();
        let mut i = 0;
        while i < self.body.len() {
            let name = nojunk(&self.body[i]);
            if curonly && !name.contains("Current") {
                i += n + 3;
                continue;
            }
            let mer = self.body.get(i + 1).map(|s| nojunk(s)).unwrap_or("");
            if list == 2 {
                out.push_str(&format!("{name}\t{mer}\n"));
            } else {
                out.push_str(&format!("{name}\n"));
            }
            i += n + 3;
        }
        out
    }

    pub fn find(&self, location: &str, curonly: bool) -> Option<usize> {
        self.body.iter().position(|l| {
            let l = nojunk(l);
            (!curonly || l.contains("Current")) && slackcmp(l, location)
        })
    }
}

fn is_skipped(line: &str) -> bool {
    line.is_empty() || line.starts_with('#') || line.starts_with('\r')
}

pub fn hhmm2seconds(hhmm: &str) -> i64 {
    let s = hhmm.trim_start();
    let mut parts = s.splitn(2, ':');
    let h = parts.next().and_then(crate::util::c_atoi_prefix);
    let m = parts.next().and_then(crate::util::c_atoi_prefix);
    let (Some(h), Some(mut m)) = (h, m) else {
        barf("Tidelib Fatal Error:  BADHHMM\nOffset must be of the form [-]HH:MM where HH is hours and MM is minutes.");
    };
    if h < 0 || hhmm.starts_with('-') {
        m = -m;
    }
    h * 3600 + m * 60
}

impl LegacyFile {
    pub fn parse(text: &str) -> Result<LegacyFile, String> {
        let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
        let mut i = 0usize;
        let next_line = |i: &mut usize| -> Option<&str> {
            while *i < lines.len() {
                let l = lines[*i];
                *i += 1;
                if !is_skipped(l) {
                    return Some(l);
                }
            }
            None
        };
        let eof = || "Unexpected end of harmonics file".to_string();
        let num_csts: usize = next_line(&mut i)
            .and_then(|l| l.split_whitespace().next())
            .and_then(|t| t.parse().ok())
            .ok_or_else(eof)?;
        let mut speeds = Vec::with_capacity(num_csts);
        for _ in 0..num_csts {
            let l = next_line(&mut i).ok_or_else(eof)?;
            let v: f64 = l.split_whitespace().nth(1).and_then(|t| t.parse().ok()).ok_or("bad constituent speed")?;
            speeds.push(v);
        }
        let first_year: i64 = next_line(&mut i)
            .and_then(|l| l.split_whitespace().next())
            .and_then(|t| t.parse().ok())
            .ok_or_else(eof)?;

        let table = |i: &mut usize| -> Result<Vec<Vec<f64>>, String> {
            let count: usize = next_line(i)
                .and_then(|l| l.split_whitespace().next())
                .and_then(|t| t.parse().ok())
                .ok_or_else(eof)?;
            let mut tokens: Vec<String> = Vec::new();
            while *i < lines.len() {
                let l = lines[*i];
                *i += 1;
                let mut end = false;
                for t in l.split_whitespace() {
                    if t == "*END*" {
                        end = true;
                        break;
                    }
                    tokens.push(t.to_string());
                }
                if end {
                    break;
                }
            }
            let mut rows = Vec::with_capacity(num_csts);
            let mut it = tokens.into_iter();
            for _ in 0..num_csts {
                it.next().ok_or_else(eof)?;
                let mut row = Vec::with_capacity(count);
                for _ in 0..count {
                    let v: f64 = it.next().and_then(|t| t.parse().ok()).ok_or("bad harmonics table value")?;
                    row.push(v);
                }
                rows.push(row);
            }
            Ok(rows)
        };
        let epochs = table(&mut i)?;
        let nodes = table(&mut i)?;

        let body: Vec<String> = lines[i..].iter().filter(|l| !is_skipped(l)).map(|l| l.to_string()).collect();
        Ok(LegacyFile { speeds, first_year, epochs, nodes, body })
    }
}

fn is_tcd_name(name: &str) -> bool {
    name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(".tcd")
}

impl Ctx {
    fn set_units_from(&mut self, units: &str) {
        self.units = units.to_string();
        self.loadunits = self.units.clone();
        match findunit(&self.units) {
            None => self.units_abbrv = self.units.clone(),
            Some(a) => {
                if self.units == KNOWN_UNITS[a].name {
                    self.units_abbrv = KNOWN_UNITS[a].abbrv.to_string();
                } else {
                    self.units_abbrv = self.units.clone();
                    self.units = KNOWN_UNITS[a].name.to_string();
                }
            }
        }
    }

    pub fn load_data(&mut self) -> bool {
        let path = self.hfile_name.clone();
        if is_tcd_name(&path) {
            let tcd = match Tcd::open(Path::new(&path)) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Could not open harmonics file '{path}': {e}");
                    barf("Tidelib Fatal Error:  CANTOPENFILE\nCould not open a file.");
                }
            };
            self.num_csts = tcd.constituents as usize;
            self.first_year = tcd.start_year as i64;
            self.num_epochs = tcd.number_of_years as i64;
            self.num_nodes = self.num_epochs;
            self.cst_speeds = tcd.speeds.iter().map(|s| s * (PI / 648000.0)).collect();
            self.cst_epochs = tcd
                .equilibrium
                .iter()
                .map(|row| row.iter().map(|&e| e as f64 * (PI / 180.0)).collect())
                .collect();
            self.cst_nodes = tcd.node_factor.iter().map(|row| row.iter().map(|&n| n as f64).collect()).collect();
            self.loc_amp = vec![0.0; self.num_csts];
            self.loc_epoch = vec![0.0; self.num_csts];
            self.work = vec![0.0; self.num_csts];

            if self.list != 0 {
                for r in &tcd.records {
                    let line = format!("{}\n", r.name);
                    self.print(&line);
                }
                return true;
            }
            let Some(recnum) = tcd.find_station(&self.location) else {
                eprintln!("Could not find location '{}' in harmonics file {}", self.location, path);
                return false;
            };
            let tr = match tcd.read_record(recnum) {
                Ok(r) => r,
                Err(_) => {
                    eprintln!("Could not open tide record for {} in TCD file {}", self.location, path);
                    barf("Tidelib Fatal Error:  CANTOPENFILE\nCould not open a file.");
                }
            };
            if let Some(l) = tr.legalese {
                let legal = tcd.legalese(l).to_string();
                if legal != "Unknown" && legal != "NULL" && !legal.is_empty() {
                    self.print(&format!("{legal}\n"));
                }
            }
            let units = tcd.level_unit(tr.level_units).to_string();
            self.iscurrent = units.contains("nots");
            self.meridian = (((tr.zone_offset / 100) * 60 + (tr.zone_offset % 100)) * 60) as i64;
            self.tzfile = tcd.tzfile(tr.tzfile).to_string();
            self.datum = tr.datum_offset as f64;
            self.set_units_from(&units);
            for a in 0..self.num_csts {
                self.loc_amp[a] = tr.amplitude[a] as f64;
                self.loc_epoch[a] = tr.epoch[a] as f64 * (PI / 180.0);
            }
            true
        } else {
            let bytes = match fs::read(&path) {
                Ok(b) => b,
                Err(_) => {
                    eprintln!("Could not open harmonics file '{path}'");
                    barf("Tidelib Fatal Error:  CANTOPENFILE\nCould not open a file.");
                }
            };
            let text = latin1(&bytes);
            let file = match LegacyFile::parse(&text) {
                Ok(f) => f,
                Err(e) => barf(format!("{e} '{path}'")),
            };
            self.num_csts = file.speeds.len();
            self.cst_speeds = file.speeds.iter().map(|s| s * (PI / 648000.0)).collect();
            self.first_year = file.first_year;
            self.num_epochs = file.epochs.first().map(|r| r.len()).unwrap_or(0) as i64;
            self.num_nodes = file.nodes.first().map(|r| r.len()).unwrap_or(0) as i64;
            self.cst_epochs = file
                .epochs
                .iter()
                .map(|row| row.iter().map(|&e| e * (PI / 180.0)).collect())
                .collect();
            self.cst_nodes = file.nodes.clone();
            self.loc_amp = vec![0.0; self.num_csts];
            self.loc_epoch = vec![0.0; self.num_csts];
            self.work = vec![0.0; self.num_csts];

            if self.list != 0 {
                let out = file.list(self.curonly != 0, self.list);
                self.print(&out);
                return true;
            }
            let found = file.find(&self.location, self.curonly != 0);
            let Some(pos) = found else {
                if self.curonly != 0 {
                    eprintln!("Could not find current set '{}' in harmonics file {}", self.location, path);
                } else {
                    eprintln!("Could not find location '{}' in harmonics file {}", self.location, path);
                }
                return false;
            };
            let st = match file.station_at(pos) {
                Ok(st) => st,
                Err(e) => barf(e),
            };
            self.location = st.name.clone();
            self.iscurrent = self.location.contains("Current");
            self.meridian = hhmm2seconds(&st.meridian_line);
            let mut mt = st.meridian_line.split_whitespace();
            mt.next();
            self.tzfile = mt.next().map(|s| s.to_string()).unwrap_or_else(|| "UTC0".into());
            let mut dt = st.datum_line.split_whitespace();
            self.datum = dt.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let units = dt.next().map(|s| s.to_string()).unwrap_or_else(|| "unknown".into());
            self.set_units_from(&units);
            for (a, &(amp, ep)) in st.constituents.iter().enumerate() {
                if amp < 0.0 {
                    barf(format!("Location = {}\nASSERT failure - negative amplitude", self.location));
                }
                self.loc_amp[a] = amp;
                self.loc_epoch[a] = ep * (PI / 180.0);
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# comment\n2\nM2 28.9841042\nS2 30.0\n# years\n1970\n2\nM2 1.0 2.0\nS2 3.0\n4.0 *END*\n2\nM2 0.9 1.1\nS2 1.0 1.0\n*END*\nSomewhere, Nowhere\n-5:00 :America/New_York\n1.5 feet\nM2 1.0 90.0\nS2 0.5 180.0\n";

    #[test]
    fn parse_legacy_file() {
        let f = LegacyFile::parse(SAMPLE).unwrap();
        assert_eq!(f.speeds, vec![28.9841042, 30.0]);
        assert_eq!(f.first_year, 1970);
        assert_eq!(f.epochs, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
        assert_eq!(f.nodes, vec![vec![0.9, 1.1], vec![1.0, 1.0]]);
        let pos = f.find("somewhere", false).unwrap();
        let st = f.station_at(pos).unwrap();
        assert_eq!(st.name, "Somewhere, Nowhere");
        assert_eq!(st.constituents[1], (0.5, 180.0));
        assert_eq!(f.list(false, 1), "Somewhere, Nowhere\n");
    }

    #[test]
    fn hhmm() {
        assert_eq!(hhmm2seconds("-5:00 :America/New_York"), -18000);
        assert_eq!(hhmm2seconds("-0:30"), -1800);
        assert_eq!(hhmm2seconds("5:30"), 19800);
    }
}
