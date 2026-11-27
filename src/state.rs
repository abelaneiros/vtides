use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

use crate::index::{IdxEntry, Index};
use crate::zone::Zone;

pub const TIDE_BAD_TIME: i64 = i64::MIN;
pub const MAX_SECTION: usize = 3;
pub const MODE_HAIRY: usize = 0;
pub const MODE_GRAPH: usize = 1;
pub const MODE_CLOCK: usize = 2;
pub const MODE_OVERVIEW: usize = 3;

#[derive(Debug)]
pub struct Barf(pub String);

pub fn barf(msg: impl Into<String>) -> ! {
    std::panic::panic_any(Barf(msg.into()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitType {
    Length,
    Velocity,
    Bogus,
}

pub struct Unit {
    pub name: &'static str,
    pub abbrv: &'static str,
    pub kind: UnitType,
    pub conv_factor: f64,
}

pub const KNOWN_UNITS: [Unit; 4] = [
    Unit { name: "feet", abbrv: "ft", kind: UnitType::Length, conv_factor: 0.3048 },
    Unit { name: "meters", abbrv: "m", kind: UnitType::Length, conv_factor: 1.0 },
    Unit { name: "knots", abbrv: "kt", kind: UnitType::Velocity, conv_factor: 1.0 },
    Unit { name: "knots^2", abbrv: "kt^2", kind: UnitType::Bogus, conv_factor: 1.0 },
];

pub fn findunit(unit: &str) -> Option<usize> {
    KNOWN_UNITS.iter().position(|u| u.name == unit || u.abbrv == unit)
}

#[derive(Debug, Clone, Default)]
pub struct Section {
    pub noampm: i32,
    pub tstep: i64,
    pub hinc: i32,
    pub mark: i32,
    pub marklev: f64,
    pub middle: i32,
    pub mllw: i32,
    pub linegraph: i32,
    pub lines: i32,
    pub now: i32,
    pub skinny: i32,
    pub tinc: i32,
    pub weekday: i32,
}

pub struct Ctx {
    sink: Option<Box<dyn Write>>,
    pub output_filename: Option<String>,

    pub location: String,
    pub hfile_name: String,
    pub tzfile: String,
    pub units: String,
    pub units_abbrv: String,
    pub loadunits: String,
    pub next_ht_text: String,
    pub next_ht_date: String,
    pub next_lt_text: String,
    pub next_lt_date: String,
    pub tadjust_tzname: String,
    pub tadjust_last: String,

    pub usetadjust: i32,
    pub itadjust: i64,
    pub tadjust: i64,
    pub utc: i32,
    pub list: i32,
    pub checkyear: i64,
    pub text: i32,
    pub skinny: i32,
    pub now: i32,
    pub graphmode: i32,
    pub httimeoff: i64,
    pub lttimeoff: i64,
    pub tstep: i64,
    pub middle: i32,
    pub mark: i32,
    pub mllw: i32,
    pub lines: i32,
    pub hinc: i32,
    pub tinc: i32,
    pub loctz: i32,
    pub iscurrent: bool,
    pub curonly: i32,
    pub hincmagic: i32,
    pub calendar: i32,
    pub banner: i32,
    pub weekday: i32,
    pub hairy: i32,
    pub overview: i32,
    pub linegraph: i32,
    pub ps: i32,
    pub noampm: i32,
    pub uutc: i32,
    pub have_offsets: bool,
    pub ihttimeoff: i64,
    pub ilttimeoff: i64,
    pub subproc: i32,
    pub only_tcd: i32,
    pub datemdy: i32,

    pub llevelmult: f64,
    pub hlevelmult: f64,
    pub illevelmult: f64,
    pub ihlevelmult: f64,
    pub next_ht: i64,
    pub prev_ht: i64,
    pub next_ht_adj: i64,
    pub prev_ht_adj: i64,
    pub faketime: Option<i64>,
    pub epoch: i64,
    pub mark_time_adj: i64,
    pub amplitude: f64,
    pub htleveloff: f64,
    pub ltleveloff: f64,
    pub datum: f64,
    pub marklev: f64,
    pub absmax: f64,
    pub absmin: f64,
    pub fakedatum: f64,
    pub fakeamplitude: f64,
    pub ihtleveloff: f64,
    pub iltleveloff: f64,
    pub next_ht_amplitude: f64,
    pub next_lt_amplitude: f64,

    pub num_epochs: i64,
    pub num_nodes: i64,
    pub first_year: i64,
    pub year: i64,
    pub meridian: i64,
    pub num_csts: usize,
    pub cst_speeds: Vec<f64>,
    pub cst_epochs: Vec<Vec<f64>>,
    pub cst_nodes: Vec<Vec<f64>>,
    pub loc_amp: Vec<f64>,
    pub loc_epoch: Vec<f64>,
    pub work: Vec<f64>,
    pub have_bogus: bool,
    pub convert_bogus: i32,

    pub tdt_next_epoch: i64,
    pub tdt_this_epoch: i64,
    pub tdt_this_year: i64,
    pub maxdt: [f64; 4],
    pub nbe_last_tm: i64,
    pub nbe_cache_hilo: i64,
    pub nbe_is_high: bool,
    pub sec_tlr: i64,
    pub sec_thr: i64,
    pub sec_hlr: f64,
    pub sec_hhr: f64,
    pub sec_hm: f64,
    pub sec_badflag: bool,
    pub sec_lowtime: i64,
    pub sec_hightime: i64,
    pub sec_lowlvl: f64,
    pub sec_highlvl: f64,
    pub uht_t_mark_last: i64,

    pub zone: Zone,
    pub local_zone: Zone,
    pub tz_last_name: String,

    pub index: Option<Index>,
    pub idx: IdxEntry,
    pub have_user_offsets: usize,
    pub custom_name: Option<String>,
    pub youwant: Option<String>,
    pub indexfile_name: String,
    pub userfile_name: String,
    pub alternate_path: Option<PathBuf>,

    pub num_days: i32,
    pub num_months: i32,
    pub increment_step: i32,
    pub incremental_tides: i32,
    pub sun_moon: i32,
    pub csv: i32,
    pub textascii: i32,
    pub nowarn: i32,
    pub nearestto: bool,
    pub ilat: f64,
    pub ilon: f64,
    pub sections: Vec<Section>,
    pub have_sections: bool,
    pub section_number: i64,
}

impl Default for Ctx {
    fn default() -> Self {
        Ctx::new()
    }
}

impl Ctx {
    pub fn new() -> Ctx {
        let local_zone = crate::zone::local();
        Ctx {
            sink: None,
            output_filename: None,
            location: "Baltimore (Fort McHenry), Maryland".into(),
            hfile_name: "harmonic".into(),
            tzfile: String::new(),
            units: String::new(),
            units_abbrv: String::new(),
            loadunits: String::new(),
            next_ht_text: String::new(),
            next_ht_date: String::new(),
            next_lt_text: String::new(),
            next_lt_date: String::new(),
            tadjust_tzname: String::new(),
            tadjust_last: String::new(),
            usetadjust: 0,
            itadjust: 0,
            tadjust: 0,
            utc: 0,
            list: 0,
            checkyear: 0,
            text: 0,
            skinny: 0,
            now: 0,
            graphmode: 0,
            httimeoff: 0,
            lttimeoff: 0,
            tstep: 180,
            middle: 0,
            mark: 0,
            mllw: 0,
            lines: 1,
            hinc: 0,
            tinc: 0,
            loctz: 0,
            iscurrent: false,
            curonly: 0,
            hincmagic: 0,
            calendar: 0,
            banner: 0,
            weekday: 0,
            hairy: 0,
            overview: 0,
            linegraph: 0,
            ps: 0,
            noampm: 0,
            uutc: 0,
            have_offsets: false,
            ihttimeoff: 0,
            ilttimeoff: 0,
            subproc: 1,
            only_tcd: 0,
            datemdy: 0,
            llevelmult: 1.0,
            hlevelmult: 1.0,
            illevelmult: 1.0,
            ihlevelmult: 1.0,
            next_ht: 0,
            prev_ht: 0,
            next_ht_adj: 0,
            prev_ht_adj: 0,
            faketime: None,
            epoch: 0,
            mark_time_adj: 0,
            amplitude: 0.0,
            htleveloff: 0.0,
            ltleveloff: 0.0,
            datum: 0.0,
            marklev: 0.0,
            absmax: 0.0,
            absmin: 0.0,
            fakedatum: 0.0,
            fakeamplitude: 0.0,
            ihtleveloff: 0.0,
            iltleveloff: 0.0,
            next_ht_amplitude: 0.0,
            next_lt_amplitude: 0.0,
            num_epochs: 0,
            num_nodes: 0,
            first_year: 0,
            year: 0,
            meridian: 0,
            num_csts: 0,
            cst_speeds: Vec::new(),
            cst_epochs: Vec::new(),
            cst_nodes: Vec::new(),
            loc_amp: Vec::new(),
            loc_epoch: Vec::new(),
            work: Vec::new(),
            have_bogus: false,
            convert_bogus: 0,
            tdt_next_epoch: TIDE_BAD_TIME,
            tdt_this_epoch: TIDE_BAD_TIME,
            tdt_this_year: i64::MIN,
            maxdt: [0.0; 4],
            nbe_last_tm: TIDE_BAD_TIME,
            nbe_cache_hilo: 0,
            nbe_is_high: false,
            sec_tlr: 0,
            sec_thr: 0,
            sec_hlr: 0.0,
            sec_hhr: 0.0,
            sec_hm: 0.0,
            sec_badflag: false,
            sec_lowtime: 0,
            sec_hightime: 0,
            sec_lowlvl: 0.0,
            sec_highlvl: 0.0,
            uht_t_mark_last: 0,
            zone: local_zone.clone(),
            local_zone,
            tz_last_name: String::new(),
            index: None,
            idx: IdxEntry::default(),
            have_user_offsets: 0,
            custom_name: None,
            youwant: None,
            indexfile_name: "harmonic.idx".into(),
            userfile_name: "userfile.idx".into(),
            alternate_path: None,
            num_days: 5,
            num_months: 1,
            increment_step: 60,
            incremental_tides: 0,
            sun_moon: 0,
            csv: 0,
            textascii: 0,
            nowarn: 0,
            nearestto: false,
            ilat: 0.0,
            ilon: 0.0,
            sections: vec![Section::default(); MAX_SECTION + 1],
            have_sections: false,
            section_number: 0,
        }
    }

    pub fn print(&mut self, s: &str) {
        if self.sink.is_none() {
            let sink: Box<dyn Write> = match &self.output_filename {
                Some(name) => match File::create(name) {
                    Ok(f) => Box::new(BufWriter::new(f)),
                    Err(e) => barf(format!("Tidelib Fatal Error:  CANTOPENFILE\nfopen: {e}\nCould not open a file.")),
                },
                None => Box::new(BufWriter::new(io::stdout())),
            };
            self.sink = Some(sink);
        }
        if let Some(w) = self.sink.as_mut() {
            let _ = w.write_all(s.as_bytes());
        }
    }

    pub fn flush(&mut self) {
        if let Some(w) = self.sink.as_mut() {
            let _ = w.flush();
        }
    }

    pub fn set_sink(&mut self, w: Box<dyn Write>) {
        self.sink = Some(w);
    }

    pub fn take_sink(&mut self) -> Option<Box<dyn Write>> {
        self.sink.take()
    }

    pub fn bogus_amplitude(&self, mpy: f64) -> f64 {
        if !self.have_bogus || self.convert_bogus == 0 {
            mpy * self.amplitude
        } else if mpy >= 0.0 {
            (mpy * self.amplitude).sqrt()
        } else {
            -(-mpy * self.amplitude).sqrt()
        }
    }
}

impl Drop for Ctx {
    fn drop(&mut self) {
        self.flush();
    }
}
