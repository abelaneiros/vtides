use std::path::Path;

use crate::args::{read_config_file, ArgStack, FileSearch};
use crate::harmonics::hhmm2seconds;
use crate::index::{IdxEntry, Index};
use crate::state::{barf, Ctx, Section, MAX_SECTION, MODE_CLOCK, MODE_GRAPH, MODE_HAIRY, MODE_OVERVIEW};
use crate::timelib::tz_time2sec;
use crate::timeutil::{year_of, DAYSECONDS};
use crate::zone::{self, Zone};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const AGTSTEP: i64 = 20;
const BANTSTEP: i64 = 10;
const CONFIG_NAMES: [&str; 2] = ["vtides.cfg", "WXTide32.cfg"];

const GUI_ONLY_FLAGS: &[&str] = &[
    "-append", "-autosave", "-calib", "-caption", "-depthlines", "-locmap", "-mapcues", "-mapgrid", "-mapmpy", "-moon",
    "-onedate", "-onlyone", "-scrollbar", "-showlevels", "-stagger", "-staggerfloat", "-test", "-toplines", "-ps",
];
const GUI_ONLY_WITH_ARG: &[&str] = &[
    "-bg", "-bgday", "-bgnite", "-bmp", "-fgfall", "-fgmapdot", "-fgcurdot", "-fgmark", "-fgmiddle", "-fgmllw", "-fgrise",
    "-fgtext", "-iconstyle", "-onesc", "-tooltray", "-mru", "-maxmru",
];

pub fn usage() -> String {
    r#"Usage:
vtides [-24]                    Use 24-hour time, not AM / PM
       [-autokt]                Auto change knots^2 to knots
       [-banner]                Sideways ASCII tide graph
       [-calen [N]]             Make month tide calendar for N months
       [-check YYYY]            Check for errors in equilibrium arguments
       [-config {filename | -}] Read configuration file / stdin
       [-csv]                   Comma separated output for text tides
       [-cur]                   Restrict -location search to currents
       [-custname "name"]       Name of custom station, only used with custom
                                station offsets (-htoff, -hloff, -ltoff, -htoff)
       [-datemdy]               Shows dates as mm-dd-yyyy instead of yyyy-mm-dd
       [-graph]                 With -textascii, graph two days of tides
       [-gstart YYYY:MM:DD:HH:MM]  Time at which to start text output
       [-gstretch N.NN]         Adjust graph detail vs. time span
       [-help]                  Send usage to standard output
       [-hfile ...]             Location and name of harmonics file
       [-hloff [{-|x}]N.NN]     Tide level offset for high tide
       [-htoff [-]HH:MM]        Time offset for high tide
       [-incremental [minutes]] Show incremental tide levels
       [-incrementstep N]       Default step in minutes for -incremental
       [-indexfile {filename}]  Name of index file
       [-list [N]]              List all locations in index N1=DMS, N2=DDD.dddd
       [-lloff [{-|x}]N.NN]     Tide level offset for low tide
       [-location "Name"]       Location to show tides for
       [-loctz]                 Use time zone of location
       [-ltoff [-]HH:MM]        Time offset for low tide
       [-mark [-]N.NN]          Mark crossings of the specified tide level
       [-marklev [-]N.NN]       Sets mark level independent of -mark
       [-middle]                Draw line near mean tide level
       [-mllw]                  Draw line at mean lower low water level
       [-nearest LON LAT]       Auto-selects nearest station to Lon/Lat (D.MMmm)
       [-nofill]                Line graph instead of filled-in graph
       [-nolines]               Suppress day separators in ASCII graph
       [-now]                   Mark the current time on the ASCII graph
       [-nowarn]                Suppress big ugly warning message
       [-numdays [N]]           Number of days of incremental tides
       [-nummonths [N]]         Number of months of calendar tides
       [-onlytcd N]             Only use binary TCD file locations when N=1
       [-raw YYYY:MM:DD:HH:MM [HH:MM]] Raw output from gstart to time, opt step
       [-skinny]                Trim the fat
       [-stats YYYY:MM:DD:HH:MM]  Find stats from gstart to this time
       [-subproc N]             Set subordinate proc to 0:Fast, 1:NOAA, 2:NOAA/datum
       [-sunmoon]               Show sun/moon rise/set on text tides
       [-text [N]]              List N days of tides
       [-textascii [N]]         ASCII graph of the tides
       [-textfile filepath]     Redirect text output to file
       [-thin]                  Leave out year and time zone
       [-tz {[-]HH:MM | Name}]  Fixed time zone offset or IANA time zone name
       [-units {ft|m|kt|kt^2}]  Convert units where applicable
       [-userfile {filename}]   Name of user station index file
       [-utc]                   Show timestamps in UTC
       [-uutc]                  User's times (gstart, etc.) are in UTC
       [-version]               Print vtides version
       [-weekday]               Show day of week in printed dates

Time format example -- half past midnight, June 1, 1995:  1995:06:01:00:30
Configuration is read from vtides.cfg (or WXTide32.cfg) in the current
directory or next to the executable.
"#
        .to_string()
}

pub fn version_text() -> String {
    format!(
        "vtides {VERSION}\n\
A fork of WXTide32 4.7 (based on XTide 1.6.2 source), ported to Rust by Abel ANEIROS.\n\
This is free software under the GNU General Public License, version 2 or later.\n"
    )
}

pub fn warning_text() -> &'static str {
    r#" vtides (C) 2026 Abel ANEIROS. Fork of WXTide32 (C) 1998-2007 Michael Hopper.
 Based on XTide (C) 1996 David Flater.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A
PARTICULAR PURPOSE. See the GNU General Public License for more details.

 *** DO NOT RELY ON THE PREDICTIONS OF THIS PROGRAM FOR DECISIONS THAT CAN ***
 ***      RESULT IN HARM TO ANYONE OR ANYTHING.  REALLY.  I MEAN IT.       ***
  (Use -nowarn to suppress this message)
"#
}

pub enum Outcome {
    Done,
    Exit(i32),
}

struct Run {
    ctx: Ctx,
    stack: ArgStack,
    files: FileSearch,
    have_params: bool,
    stoptime: i64,
    rawstep: i64,
    ignored: Vec<String>,
}

fn int_arg(stack: &mut ArgStack) -> i32 {
    let Some(a) = stack.pop() else { barf("Tidelib Fatal Error:  BADINTEGER\nMissing integer argument.") };
    match crate::util::c_atoi_prefix(&a) {
        Some(v) => v as i32,
        None => barf("Tidelib Fatal Error:  BADINTEGER\nInteger arguments must be in the form [-]N."),
    }
}

fn int_arg_if(stack: &mut ArgStack, cur: &mut i32, def: i32) {
    if stack.dataarg() {
        *cur = int_arg(stack);
    } else if def != 0 {
        *cur = def;
    }
}

fn float_of(a: &str) -> f64 {
    match crate::util::c_atof_prefix(a) {
        Some(v) => v,
        None => barf("Tidelib Fatal Error:  BADFLOAT\nFloating point arguments must be in the form [-]N.NN."),
    }
}

fn float_arg(stack: &mut ArgStack) -> f64 {
    let Some(a) = stack.pop() else { barf("Tidelib Fatal Error:  BADFLOAT\nMissing number argument.") };
    float_of(&a)
}

fn str_arg(stack: &mut ArgStack) -> String {
    match stack.pop() {
        Some(a) => a,
        None => barf("Tidelib Fatal Error:  ARGERR\nMissing argument."),
    }
}

impl Ctx {
    fn section_what(&mut self) -> usize {
        let n = if self.hairy != 0 {
            MODE_HAIRY
        } else if self.overview != 0 {
            MODE_OVERVIEW
        } else if self.graphmode != 0 {
            MODE_GRAPH
        } else {
            MODE_CLOCK
        };
        self.section_number = n as i64;
        n
    }

    fn section_init(&mut self) {
        self.have_sections = true;
        self.noampm = 0;
        self.tstep = 180;
        self.hinc = 0;
        self.mark = 0;
        self.marklev = 0.0;
        self.middle = 0;
        self.mllw = 0;
        self.linegraph = 0;
        self.lines = 1;
        self.now = 0;
        self.skinny = 0;
        self.tinc = 0;
        self.weekday = 0;
    }

    fn section_write(&mut self, n: i64) {
        if n < 0 || n as usize > MAX_SECTION {
            return;
        }
        self.sections[n as usize] = Section {
            noampm: self.noampm,
            tstep: self.tstep,
            hinc: self.hinc,
            mark: self.mark,
            marklev: self.marklev,
            middle: self.middle,
            mllw: self.mllw,
            linegraph: self.linegraph,
            lines: self.lines,
            now: self.now,
            skinny: self.skinny,
            tinc: self.tinc,
            weekday: self.weekday,
        };
    }

    fn section_read(&mut self, n: usize) {
        if n > MAX_SECTION {
            return;
        }
        let s = self.sections[n].clone();
        self.noampm = s.noampm;
        self.tstep = s.tstep;
        self.hinc = s.hinc;
        self.mark = s.mark;
        self.marklev = s.marklev;
        self.middle = s.middle;
        self.mllw = s.mllw;
        self.linegraph = s.linegraph;
        self.lines = s.lines;
        self.now = s.now;
        self.skinny = s.skinny;
        self.tinc = s.tinc;
        self.weekday = s.weekday;
    }

    fn section_save(&mut self) {
        let n = self.section_what();
        self.section_write(n as i64);
    }
}

fn makelonlatstr(lon: f64, lat: f64, use3: i32) -> String {
    let lon_ch = if lon < 0.0 { 'W' } else { 'E' };
    let lat_ch = if lat < 0.0 { 'S' } else { 'N' };
    if use3 < 2 {
        let i_lon = (lon.abs() * 6000.0 + 0.5) as i64;
        let i_lat = (lat.abs() * 6000.0 + 0.5) as i64;
        let lon_deg = i_lon / 6000;
        let lon_min = ((i_lon % 6000) as f32 * 0.01f32) as f64;
        let lat_deg = i_lat / 6000;
        let lat_min = ((i_lat % 6000) as f32 * 0.01f32) as f64;
        if use3 != 0 {
            format!("{lon_deg:>3}°{lon_min:05.2}'{lon_ch}, {lat_deg:>3}°{lat_min:05.2}'{lat_ch}")
        } else {
            format!("{lon_deg}°{lon_min:.2}'{lon_ch}, {lat_deg}°{lat_min:.2}'{lat_ch}")
        }
    } else {
        format!("{:8.4}°{}, {:7.4}°{}", lon.abs(), lon_ch, lat.abs(), lat_ch)
    }
}

fn cvt_dmm_2_deg(v: f64) -> f64 {
    let t_deg = (v * 10000.0 + if v < 0.0 { -0.5 } else { 0.5 }) as i64;
    let t_min = t_deg % 10000;
    let result = (t_deg / 10000) as f64 + t_min as f64 / 6000.0;
    if t_deg.abs() < 1800000 && t_min.abs() < 6000 {
        result
    } else {
        v
    }
}

impl Run {
    fn new(ctx: Ctx) -> Run {
        Run {
            ctx,
            stack: ArgStack::default(),
            files: FileSearch::new(),
            have_params: false,
            stoptime: 0,
            rawstep: 0,
            ignored: Vec::new(),
        }
    }

    fn find_default_config(&mut self) -> Option<String> {
        CONFIG_NAMES.iter().find_map(|name| self.files.find_config(name))
    }

    fn setup(&mut self, argv: &[String]) {
        if let Ok(v) = std::env::var("LOCATION") {
            self.ctx.location = v;
        }
        if let Ok(v) = std::env::var("HFILE") {
            self.ctx.hfile_name = v;
        }
        let mut cmdline: Vec<String> = argv.to_vec();
        let mut have_config = false;
        if let Some(first) = cmdline.first().cloned() {
            if !first.starts_with('-') {
                let (path, ok) = self.files.check_file_path(&first);
                let lower = path.to_lowercase();
                if ok && (lower.ends_with(".wxt") || lower.ends_with(".cfg")) {
                    if let Some(a) = read_config_file(Path::new(&path), true) {
                        self.stack.push_front_all(a);
                        have_config = true;
                    }
                }
                if !have_config {
                    println!("Ignoring improper command line format: [{}]", argv.join(" "));
                    cmdline.clear();
                    self.ctx.nowarn = 1;
                } else {
                    cmdline.remove(0);
                }
            }
        }
        self.have_params = cmdline.iter().any(|a| a.contains('-'));
        if have_config {
            self.stack.push_front_all(cmdline);
        } else {
            self.stack.push_front_all(cmdline);
            if let Some(cfg) = self.find_default_config() {
                if let Some(a) = read_config_file(Path::new(&cfg), true) {
                    self.stack.push_front_all(a);
                }
            }
        }
    }

    fn process_args(&mut self) -> Option<Outcome> {
        while let Some(arg) = self.stack.pop() {
            let c = &mut self.ctx;
            let st = &mut self.stack;
            match arg.as_str() {
                "-config" => {
                    let f = str_arg(st);
                    match read_config_file(Path::new(&f), true) {
                        Some(a) => st.push_front_all(a),
                        None => barf("Tidelib Fatal Error:  CONFIGFAIL\nCould not open the specified configuration file."),
                    }
                }
                "-gfont" | "-tfont" => {
                    int_arg(st);
                    str_arg(st);
                    self.ignored.push(arg.clone());
                }
                "-hfile" => {
                    let f = str_arg(st);
                    c.hfile_name = self.files.check_file_path(&f).0;
                }
                "-gstart" => {
                    let s = str_arg(st);
                    c.faketime = Some(c.parse_time_string(&s));
                }
                "-stats" => {
                    let s = str_arg(st);
                    self.stoptime = c.parse_time_string(&s);
                }
                "-raw" => {
                    let s = str_arg(st);
                    self.stoptime = c.parse_time_string(&s);
                    if st.dataarg() {
                        let a = str_arg(st);
                        self.rawstep = hhmm2seconds(&a);
                    }
                    if self.rawstep == 0 {
                        self.rawstep = 3600;
                    }
                }
                "-test" => {
                    let mut x = 0;
                    int_arg_if(st, &mut x, 0);
                    self.ignored.push(arg.clone());
                }
                "-textascii" => {
                    c.textascii = 1;
                    int_arg_if(st, &mut c.text, -1);
                }
                "-hinc" => {
                    int_arg_if(st, &mut c.hinc, 0);
                    if c.hinc < 1 {
                        c.hinc = 1;
                        c.hincmagic = 1;
                    }
                }
                "-subproc" => {
                    c.subproc = int_arg(st);
                    if !(0..=2).contains(&c.subproc) {
                        c.subproc = 1;
                    }
                }
                "-tinc" => {
                    int_arg_if(st, &mut c.tinc, 0);
                    if c.tinc < 1 {
                        c.tinc = 1;
                    }
                }
                "-tz" => {
                    let a = str_arg(st);
                    if a.chars().next().map(|ch| ch.is_ascii_alphabetic()).unwrap_or(false) {
                        c.tadjust_last = a.clone();
                        c.tadjust_tzname = a;
                        c.usetadjust = 2;
                        c.utc = 0;
                        c.loctz = 0;
                    } else {
                        c.tadjust_last = a.clone();
                        let (mut v, _) = tz_time2sec(&a);
                        c.itadjust = v;
                        if v != 0 {
                            v = v.clamp(-DAYSECONDS, DAYSECONDS);
                            c.itadjust = v;
                            c.tadjust = v;
                            c.usetadjust = 1;
                            c.utc = 1;
                            c.loctz = 0;
                        }
                    }
                }
                "-tzsave" => {
                    let a = str_arg(st);
                    c.tadjust_last = a.clone();
                    if a.chars().next().map(|ch| ch.is_ascii_alphabetic()).unwrap_or(false) {
                        c.tadjust_tzname = a;
                    } else {
                        c.itadjust = tz_time2sec(&a).0;
                    }
                }
                "-graph" => {
                    if c.have_sections {
                        c.section_save();
                        c.overview = 0;
                        c.section_read(MODE_GRAPH);
                    }
                    c.graphmode = 1;
                    c.hairy = 0;
                }
                "-gstretch" => {
                    let g = float_arg(st);
                    if g <= 0.0 {
                        barf("Tidelib Fatal Error:  STRETCHTOOSMALL\nThe stretch factor must be greater than zero.");
                    }
                    c.tstep = (180.0 / g) as i64;
                    if c.tstep <= 0 {
                        barf("Tidelib Fatal Error:  STRETCHTOOBIG\nThe stretch factor is too big.");
                    }
                }
                "-hairy" => {
                    if c.have_sections {
                        c.section_save();
                        c.section_read(MODE_HAIRY);
                    }
                    c.hairy = 1;
                    c.graphmode = 0;
                    c.overview = 0;
                }
                "-overview" => {
                    if c.have_sections {
                        c.section_save();
                        c.section_read(MODE_OVERVIEW);
                    }
                    c.overview = 1;
                    c.hairy = 0;
                    c.graphmode = 1;
                }
                "-loctz" => {
                    c.loctz = 1;
                    c.utc = 0;
                    c.usetadjust = 0;
                    c.tadjust = 0;
                }
                "-calen" => {
                    c.calendar = 1;
                    int_arg_if(st, &mut c.num_months, 0);
                }
                "-mark" => {
                    c.mark = 1;
                    c.marklev = float_arg(st);
                }
                "-utc" => {
                    c.utc = 1;
                    c.usetadjust = 0;
                    c.tadjust = 0;
                    c.loctz = 0;
                }
                "-hloff" | "-lloff" => {
                    let high = arg == "-hloff";
                    let mut mult = 1.0;
                    let mut off = 0.0;
                    loop {
                        let a = str_arg(st);
                        if a.starts_with('*') || a.starts_with('x') {
                            mult = float_of(&a[1..]);
                            if mult <= 0.0 {
                                barf("Tidelib Fatal Error:  BADMULT\nLevel multipliers must be greater than zero.");
                            }
                        } else {
                            off = float_of(&a);
                        }
                        if !st.dataarg() {
                            break;
                        }
                    }
                    if high {
                        c.ihlevelmult = mult;
                        c.ihtleveloff = off;
                    } else {
                        c.illevelmult = mult;
                        c.iltleveloff = off;
                    }
                }
                "-htoff" => {
                    let a = str_arg(st);
                    c.ihttimeoff = hhmm2seconds(&a);
                }
                "-ltoff" => {
                    let a = str_arg(st);
                    c.ilttimeoff = hhmm2seconds(&a);
                }
                "-version" => {
                    print!("{}", version_text());
                    return Some(Outcome::Done);
                }
                "-indexfile" => {
                    let f = str_arg(st);
                    c.indexfile_name = self.files.check_file_path(&f).0;
                }
                "-userfile" => {
                    let f = str_arg(st);
                    c.userfile_name = self.files.check_file_path(&f).0;
                }
                "-nearest" => {
                    c.nearestto = true;
                    c.ilon = float_arg(st);
                    c.ilat = float_arg(st);
                }
                "-SectionStart" => {
                    c.section_number = int_arg(st) as i64;
                    str_arg(st);
                    c.section_init();
                }
                "-SectionEnd" => {
                    c.section_number = int_arg(st) as i64;
                    str_arg(st);
                    let n = c.section_number;
                    c.section_write(n);
                    let w = c.section_what();
                    c.section_read(w);
                }
                "-24" => int_arg_if(st, &mut c.noampm, 1),
                "-autokt" => int_arg_if(st, &mut c.convert_bogus, 1),
                "-banner" => int_arg_if(st, &mut c.banner, 1),
                "-check" => c.checkyear = int_arg(st) as i64,
                "-csv" => int_arg_if(st, &mut c.csv, 1),
                "-cur" => int_arg_if(st, &mut c.curonly, 1),
                "-custname" => c.custom_name = Some(str_arg(st)),
                "-datemdy" => int_arg_if(st, &mut c.datemdy, 1),
                "-incremental" => int_arg_if(st, &mut c.incremental_tides, -1),
                "-incrementstep" => c.increment_step = int_arg(st),
                "-keepindex" => {}
                "-list" => int_arg_if(st, &mut c.list, 1),
                "-listtz" => c.list = 1,
                "-location" => c.location = str_arg(st),
                "-marklev" => c.marklev = float_arg(st),
                "-middle" => int_arg_if(st, &mut c.middle, 1),
                "-mllw" => int_arg_if(st, &mut c.mllw, 1),
                "-nofill" => int_arg_if(st, &mut c.linegraph, 1),
                "-nolines" => c.lines = 0,
                "-now" => int_arg_if(st, &mut c.now, 1),
                "-nowarn" => int_arg_if(st, &mut c.nowarn, 1),
                "-numdays" => c.num_days = int_arg(st),
                "-nummonths" => c.num_months = int_arg(st),
                "-onlytcd" => int_arg_if(st, &mut c.only_tcd, 1),
                "-skinny" => c.skinny = 2,
                "-sunmoon" => int_arg_if(st, &mut c.sun_moon, 1),
                "-text" => int_arg_if(st, &mut c.text, -1),
                "-textfile" => c.output_filename = Some(str_arg(st)),
                "-thin" => c.skinny = 1,
                "-units" => c.youwant = Some(str_arg(st)),
                "-uutc" => int_arg_if(st, &mut c.uutc, 1),
                "-weekday" => int_arg_if(st, &mut c.weekday, 1),
                "-WinDimMain" | "-WinDimMap" | "-WinDimText" => {
                    for _ in 0..4 {
                        int_arg(st);
                    }
                    self.ignored.push(arg.clone());
                }
                a if GUI_ONLY_FLAGS.contains(&a) => {
                    let mut x = 0;
                    int_arg_if(st, &mut x, 1);
                    self.ignored.push(arg.clone());
                }
                a if GUI_ONLY_WITH_ARG.contains(&a) => {
                    str_arg(st);
                    self.ignored.push(arg.clone());
                }
                _ => {
                    print!("{}", usage());
                    if arg != "-help" {
                        println!("\nERROR: I do not know what switch [{arg}] means.");
                        return Some(Outcome::Exit(1));
                    }
                    return Some(Outcome::Done);
                }
            }
        }
        None
    }

    fn load_index(&mut self) {
        if self.ctx.index.is_some() {
            return;
        }
        let (idx_path, ok) = self.files.check_file_path(&self.ctx.indexfile_name.clone());
        if !ok {
            return;
        }
        let (user_path, uok) = self.files.check_file_path(&self.ctx.userfile_name.clone());
        let user = if uok { Some(Path::new(&user_path)) } else { None };
        match Index::load(Path::new(&idx_path), user) {
            Ok(i) => self.ctx.index = Some(i),
            Err(e) => eprintln!("vtides: cannot read index file {idx_path}: {e}"),
        }
    }

    fn find_entry(&self, station_name: &str, rec_num: usize) -> Option<IdxEntry> {
        let idx = self.ctx.index.as_ref()?;
        if rec_num > 0 {
            if let Some(e) = idx.entries.get(rec_num - 1) {
                return Some(e.clone());
            }
        }
        let mut temp: String = station_name.chars().take(89).collect();
        let mut kind = None;
        let mut sloppy = true;
        let chars: Vec<char> = temp.chars().collect();
        if chars.len() > 4 {
            let s = chars.len() - 3;
            if chars[s] == '(' && chars[s + 2] == ')' && "TtCcUu".contains(chars[s + 1]) {
                kind = Some(chars[s + 1]);
                sloppy = false;
                temp = chars[..s - 1].iter().collect();
            }
        }
        let temp = temp.trim_start_matches(|ch: char| ch <= ' ' && ch != '\0').trim_end_matches(' ').to_string();
        idx.entries
            .iter()
            .find(|e| {
                kind.map(|k| k == e.kind).unwrap_or(true)
                    && (e.station_name == temp || (sloppy && crate::util::slackcmp(&e.station_name, &temp)))
            })
            .cloned()
    }

    fn fake_entry(&self, station_name: &str) -> IdxEntry {
        IdxEntry {
            station_name: station_name.to_string(),
            reference_name: station_name.to_string(),
            kind: if station_name.contains("Current") { 'C' } else { 'T' },
            zone: ":::".into(),
            ht_mpy: 1.0,
            lt_mpy: 1.0,
            ..Default::default()
        }
    }

    fn load_location_data(&mut self, station_name: &str, rec_num: usize) -> bool {
        let entry = if self.ctx.index.is_some() {
            match self.find_entry(station_name, rec_num) {
                Some(e) => e,
                None => return false,
            }
        } else {
            let e = self.fake_entry(station_name);
            self.ctx.location = station_name.to_string();
            e
        };
        let c = &mut self.ctx;
        let is_ref = "TC".contains(entry.kind);
        c.idx = entry.clone();
        let user_offsets = c.ihttimeoff != 0
            || c.ilttimeoff != 0
            || c.ihlevelmult != 1.0
            || c.ihtleveloff != 0.0
            || c.illevelmult != 1.0
            || c.iltleveloff != 0.0
            || c.have_user_offsets != 0;
        if rec_num == 0 && is_ref && user_offsets {
            c.have_user_offsets = entry.rec_num.max(1);
            c.idx.rec_num = 0;
            c.httimeoff = c.ihttimeoff;
            c.lttimeoff = c.ilttimeoff;
            c.hlevelmult = c.ihlevelmult;
            c.htleveloff = c.ihtleveloff;
            c.llevelmult = c.illevelmult;
            c.ltleveloff = c.iltleveloff;
        } else {
            c.have_user_offsets = 0;
            let (ht, lt) = (entry.ht_time_off, entry.lt_time_off);
            c.httimeoff = if ht.abs() < 1111 {
                ht * 60
            } else if lt.abs() < 1111 {
                lt * 60
            } else {
                0
            };
            c.lttimeoff = if lt.abs() < 1111 { lt * 60 } else { c.httimeoff };
            let (hm, lm) = (entry.ht_mpy as f64, entry.lt_mpy as f64);
            c.hlevelmult = if hm > 0.1 && hm < 10.0 {
                hm
            } else if lm > 0.1 && lm < 10.0 {
                lm
            } else {
                1.0
            };
            c.llevelmult = if lm > 0.1 && lm < 10.0 { lm } else { c.hlevelmult };
            let (ho, lo) = (entry.ht_off as f64, entry.lt_off as f64);
            c.htleveloff = if ho.abs() < 100.0 {
                ho
            } else if lo.abs() < 100.0 {
                lo
            } else {
                0.0
            };
            c.ltleveloff = if lo.abs() < 100.0 { lo } else { c.htleveloff };
            c.ihttimeoff = c.httimeoff;
            c.ilttimeoff = c.lttimeoff;
            c.ihlevelmult = c.hlevelmult;
            c.ihtleveloff = c.htleveloff;
            c.illevelmult = c.llevelmult;
            c.iltleveloff = c.ltleveloff;
        }
        c.location = entry.reference_name.clone();
        let file_name = c.index.as_ref().and_then(|i| i.file_for(entry.ref_file_num)).map(|f| f.name.clone());
        if let Some(name) = file_name {
            c.hfile_name = self.files.check_file_path(&name).0;
        }
        let c = &mut self.ctx;
        if !c.load_data() {
            return false;
        }
        c.have_offsets = false;
        c.fudge_constituents();
        c.amplitude = 0.0;
        let now_year = c.clamp_year(year_of(crate::util::now()));
        c.happy_new_year(now_year);

        if c.usetadjust == 2 {
            match zone::lookup(&c.tadjust_tzname) {
                Some(z) => c.zone = z,
                None => {
                    eprintln!("vtides: unknown time zone \"{}\", using local time", c.tadjust_tzname);
                    c.zone = c.local_zone.clone();
                }
            }
            c.utc = 0;
            c.loctz = 0;
            c.tadjust = 0;
        } else if c.loctz != 0 {
            let tz = if is_ref {
                zone::lookup(&c.tzfile)
            } else {
                entry.tzname.as_deref().and_then(zone::lookup)
            };
            match tz {
                Some(z) => {
                    c.zone = z;
                    c.utc = 0;
                    c.tadjust = 0;
                }
                None => {
                    if is_ref || entry.tzname.is_some() {
                        c.zone = c.local_zone.clone();
                        c.utc = 0;
                        c.tadjust = 0;
                    } else {
                        c.zone = Zone::fixed(entry.meridian * 60);
                        c.utc = 0;
                        c.tadjust = 0;
                    }
                }
            }
        } else if c.utc == 0 && c.tadjust == 0 {
            c.zone = c.local_zone.clone();
        }
        if c.have_user_offsets == 0 || c.custom_name.is_none() {
            c.custom_name = Some(if c.have_user_offsets != 0 { c.location.clone() } else { entry.station_name.clone() });
        }
        true
    }

    fn load_nearest_station(&mut self, ilat: f64, ilon: f64, radius: f64) -> i64 {
        let Some(idx) = self.ctx.index.as_ref() else { return radius as i64 };
        let clat = cvt_dmm_2_deg(ilat);
        let clon = cvt_dmm_2_deg(ilon);
        let mut nearest = radius;
        let mut best: Option<(String, usize)> = None;
        for e in &idx.entries {
            if !"TCtcUu".contains(e.kind) || (self.ctx.only_tcd != 0 && !e.istcd) {
                continue;
            }
            let mut dlat = clat - e.lat;
            let mut dlon = clon - e.lon;
            if dlat > 90.0 {
                dlat = 180.0 - dlat;
            } else if dlat < -90.0 {
                dlat = -180.0 - dlat;
            }
            if dlon > 180.0 {
                dlon = 360.0 - dlon;
            } else if dlon < -180.0 {
                dlon = -360.0 - dlon;
            }
            if clat.abs() > e.lat.abs() {
                dlon *= clat.to_radians().cos();
            } else {
                dlon *= e.lat.to_radians().cos();
            }
            let d = (dlat * dlat + dlon * dlon).sqrt() * 60.0;
            if nearest > d {
                nearest = d;
                best = Some((e.station_name.clone(), e.rec_num));
            }
        }
        match best {
            Some((name, rec)) => {
                if self.load_location_data(&name, rec) {
                    nearest as i64
                } else {
                    radius as i64
                }
            }
            None => radius as i64,
        }
    }

    fn list_stations(&mut self) {
        self.load_index();
        let list = self.ctx.list;
        let lines: Option<String> = self.ctx.index.as_ref().map(|idx| {
            let mut out = String::new();
            for e in &idx.entries {
                if e.kind == 'I' {
                    continue;
                }
                let kind = if "TC".contains(e.kind) {
                    "Ref"
                } else if "Uu".contains(e.kind) {
                    "Usr"
                } else {
                    "Sub"
                };
                let tc = if "UTt".contains(e.kind) { 'T' } else { 'C' };
                out.push_str(&format!("{}  {}{}  {}\n", makelonlatstr(e.lon, e.lat, list), kind, tc, e.station_name));
            }
            out
        });
        match lines {
            Some(s) => self.ctx.print(&s),
            None => {
                self.ctx.load_data();
            }
        }
    }

    fn run(&mut self, argv: &[String]) -> Outcome {
        self.setup(argv);
        if let Some(o) = self.process_args() {
            return o;
        }
        if !self.ignored.is_empty() {
            let mut seen = Vec::new();
            for a in &self.ignored {
                if !seen.contains(a) {
                    seen.push(a.clone());
                }
            }
            eprintln!("vtides: ignoring switches that only apply to the WXTide32 graphical interface: {}", seen.join(" "));
        }
        if self.ctx.nowarn == 0 {
            eprint!("{}", warning_text());
        }
        let c = &mut self.ctx;
        if c.have_sections && !self.have_params {
            let w = c.section_what();
            c.section_read(w);
        }
        if c.lines == 0 {
            c.hinc = 0;
            c.tinc = 0;
        }
        if c.banner != 0 || self.stoptime != 0 {
            c.graphmode = 0;
            c.calendar = 0;
            c.ps = 0;
        }
        if c.text == 0 && c.calendar == 0 && c.incremental_tides == 0 && c.banner == 0 && c.textascii == 0 {
            c.text = -1;
        }
        if c.banner != 0 && c.text == 0 {
            c.text = -1;
        }
        if c.calendar != 0 {
            c.incremental_tides = 0;
            c.text = 1;
            c.skinny = 2;
            c.weekday = 0;
        }
        if c.incremental_tides != 0 {
            c.text = 1;
            c.skinny = 0;
            c.weekday = 0;
        }
        if c.graphmode != 0 && c.text != 0 {
            c.skinny = 2;
        }
        if c.graphmode == 0 && c.hairy == 0 && c.ps == 0 {
            c.tinc = 0;
        }
        if c.graphmode != 0 && c.text != 0 {
            c.tstep *= AGTSTEP;
        }
        if c.banner != 0 {
            c.tstep *= BANTSTEP;
        }
        if c.faketime.is_none() {
            let mut t = crate::util::now();
            if c.graphmode != 0 && c.now != 0 {
                t -= c.tstep * (crate::tty::TEXTWIDTH as i64 >> 1);
            }
            c.faketime = Some(t);
        }

        if self.ctx.list != 0 {
            self.list_stations();
            return Outcome::Done;
        }

        self.load_index();
        if self.ctx.nearestto {
            let (lat, lon) = (self.ctx.ilat, self.ctx.ilon);
            let nearest = self.load_nearest_station(lat, lon, 5000.0);
            if nearest >= 5000 {
                eprintln!("Error: No station found near -nearest Lon/Lat.");
                return Outcome::Exit(1);
            }
            if nearest > 10 {
                eprintln!("Closest station is {nearest} NM from -nearest Lon/Lat.");
                if self.ctx.output_filename.is_some() && self.ctx.nowarn != 0 {
                    return Outcome::Exit(1);
                }
            }
        } else {
            let loc = self.ctx.location.clone();
            if !self.load_location_data(&loc, 0) {
                eprintln!("Error: Station \"{loc}\" is not listed.");
                return Outcome::Exit(1);
            }
        }

        let c = &mut self.ctx;
        if c.checkyear != 0 {
            c.check_epoch();
            return Outcome::Done;
        }
        if c.have_offsets && (c.graphmode != 0 || c.banner != 0 || self.stoptime != 0 || c.text == 0) && c.nowarn == 0 {
            eprintln!("XTide WARNING:  Interpolated tide levels may be inaccurate.");
        }
        let ft = c.faketime.unwrap_or(0);
        if self.stoptime != 0 {
            if self.rawstep != 0 {
                c.do_raw(ft, self.stoptime, self.rawstep);
            } else {
                c.do_stats(ft, self.stoptime);
            }
            return Outcome::Done;
        }
        if c.iscurrent {
            c.mark = 1;
            c.marklev = 0.0;
        }
        c.graphmode = 0;
        let csv = c.csv != 0;
        if c.textascii != 0 {
            c.tide2ascii();
        } else if c.calendar != 0 {
            c.do_calendar();
        } else if c.incremental_tides != 0 {
            c.do_incremental(csv);
        } else if c.banner != 0 {
            c.do_banner();
        } else {
            c.list_tides(csv);
        }
        Outcome::Done
    }
}

pub fn run_with(ctx: Ctx, argv: &[String]) -> i32 {
    let mut run = Run::new(ctx);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run.run(argv)));
    let code = match result {
        Ok(Outcome::Done) => 0,
        Ok(Outcome::Exit(c)) => c,
        Err(e) => {
            run.ctx.flush();
            match e.downcast::<crate::state::Barf>() {
                Ok(b) => {
                    eprintln!("{}", b.0);
                    2
                }
                Err(e) => std::panic::resume_unwind(e),
            }
        }
    };
    run.ctx.flush();
    code
}

pub fn run(argv: &[String]) -> i32 {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.payload().downcast_ref::<crate::state::Barf>().is_none() {
            default_hook(info);
        }
    }));
    run_with(Ctx::new(), argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lonlat_strings() {
        assert_eq!(makelonlatstr(-76.5783, 39.2667, 1), " 76°34.70'W,  39°16.00'N");
        assert_eq!(makelonlatstr(-76.5783, 39.2667, 2), " 76.5783°W, 39.2667°N");
        assert_eq!(makelonlatstr(-76.5783, 39.2667, 0), "76°34.70'W, 39°16.00'N");
    }

    #[test]
    fn dmm_conversion() {
        assert!((cvt_dmm_2_deg(39.1600) - (39.0 + 16.0 / 60.0)).abs() < 1e-9);
        assert!((cvt_dmm_2_deg(-76.3442) - -(76.0 + 34.42 / 60.0)).abs() < 1e-9);
    }
}
