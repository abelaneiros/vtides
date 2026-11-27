use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::bits::{bit_unpack, bits2bytes, signed_bit_unpack};
use crate::util::latin1;

#[derive(Debug, Clone)]
pub struct TcdIndexEntry {
    pub address: usize,
    pub record_size: usize,
    pub record_type: u32,
    pub reference_station: i32,
    pub tzfile: u32,
    pub latitude: f64,
    pub longitude: f64,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct TcdRecord {
    pub record_type: u32,
    pub name: String,
    pub tzfile: u32,
    pub level_units: u32,
    pub datum_offset: f32,
    pub zone_offset: i32,
    pub legalese: Option<u32>,
    pub amplitude: Vec<f32>,
    pub epoch: Vec<f32>,
}

#[derive(Debug, Default, Clone, Copy)]
struct Bits {
    header_size: u32,
    speed_bits: u32,
    speed_scale: u32,
    speed_offset: i32,
    equilibrium_bits: u32,
    equilibrium_scale: u32,
    equilibrium_offset: i32,
    node_bits: u32,
    node_scale: u32,
    node_offset: i32,
    amplitude_bits: u32,
    amplitude_scale: u32,
    epoch_bits: u32,
    epoch_scale: u32,
    constituent_bits: u32,
    record_type_bits: u32,
    latitude_scale: u32,
    latitude_bits: u32,
    longitude_scale: u32,
    longitude_bits: u32,
    record_size_bits: u32,
    station_bits: u32,
    level_unit_bits: u32,
    dir_unit_bits: u32,
    restriction_bits: u32,
    tzfile_bits: u32,
    country_bits: u32,
    datum_bits: u32,
    legalese_bits: u32,
    datum_offset_bits: u32,
    datum_offset_scale: u32,
    date_bits: u32,
    months_on_station_bits: u32,
    confidence_value_bits: u32,
    time_bits: u32,
    direction_bits: u32,
    constituent_size: u32,
    level_unit_size: u32,
    dir_unit_size: u32,
    restriction_size: u32,
    tzfile_size: u32,
    country_size: u32,
    datum_size: u32,
    legalese_size: u32,
    pedigree_bits: u32,
    pedigree_size: u32,
}

#[derive(Debug, Clone)]
pub struct Tcd {
    pub version: String,
    pub major_rev: u32,
    pub start_year: i32,
    pub number_of_years: u32,
    pub constituents: u32,
    pub constituent_names: Vec<String>,
    pub speeds: Vec<f64>,
    pub equilibrium: Vec<Vec<f32>>,
    pub node_factor: Vec<Vec<f32>>,
    pub level_units: Vec<String>,
    pub tzfiles: Vec<String>,
    pub legaleses: Vec<String>,
    pub records: Vec<TcdIndexEntry>,
    data: Vec<u8>,
    hd: Bits,
}

fn c_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    latin1(&bytes[..end])
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err("unexpected end of TCD file".into());
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn strings(&mut self, count: usize, size: usize) -> Result<Vec<String>, String> {
        let mut v = Vec::with_capacity(count);
        for _ in 0..count {
            v.push(c_string(self.take(size)?));
        }
        Ok(v)
    }

    fn strings_until_end(&mut self, max: usize, size: usize) -> Result<Vec<String>, String> {
        let start = self.pos;
        let mut v = Vec::new();
        for _ in 0..max {
            let s = c_string(self.take(size)?);
            if s == "__END__" {
                break;
            }
            v.push(s);
        }
        self.pos = start + max * size;
        Ok(v)
    }
}

fn unpack_string(buf: &[u8], pos: &mut u32) -> String {
    let mut bytes = Vec::new();
    let limit = (buf.len() as u32) * 8;
    while *pos + 8 <= limit {
        let c = bit_unpack(buf, *pos, 8) as u8;
        *pos += 8;
        if c == 0 {
            break;
        }
        bytes.push(c);
    }
    latin1(&bytes)
}

impl Tcd {
    pub fn open(path: &Path) -> Result<Tcd, String> {
        let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Tcd::parse(data)
    }

    pub fn parse(data: Vec<u8>) -> Result<Tcd, String> {
        let mut keys: HashMap<String, String> = HashMap::new();
        let mut offset = 0usize;
        let mut found_end = false;
        while offset < data.len() {
            let line_end = data[offset..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|p| offset + p)
                .unwrap_or(data.len());
            let line = latin1(&data[offset..line_end]);
            offset = line_end + 1;
            if line.contains("[END OF ASCII HEADER DATA]") {
                found_end = true;
                break;
            }
            let Some(eq) = line.find('=') else {
                return Err(format!("invalid tide db header line: {line}"));
            };
            let key = line[..eq].trim().to_string();
            let value = line[eq + 1..].trim().to_string();
            keys.insert(key, value);
        }
        if !found_end {
            return Err("not a TCD file (no ASCII header)".into());
        }
        let version = keys.get("[VERSION]").cloned().ok_or("no version found in tide db header")?;
        let num = |k: &str| -> i64 { keys.get(k).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0) };
        let u = |k: &str| -> u32 { num(k) as u32 };
        let hd = Bits {
            header_size: u("[HEADER SIZE]"),
            speed_bits: u("[SPEED BITS]"),
            speed_scale: u("[SPEED SCALE]"),
            speed_offset: num("[SPEED OFFSET]") as i32,
            equilibrium_bits: u("[EQUILIBRIUM BITS]"),
            equilibrium_scale: u("[EQUILIBRIUM SCALE]"),
            equilibrium_offset: num("[EQUILIBRIUM OFFSET]") as i32,
            node_bits: u("[NODE BITS]"),
            node_scale: u("[NODE SCALE]"),
            node_offset: num("[NODE OFFSET]") as i32,
            amplitude_bits: u("[AMPLITUDE BITS]"),
            amplitude_scale: u("[AMPLITUDE SCALE]"),
            epoch_bits: u("[EPOCH BITS]"),
            epoch_scale: u("[EPOCH SCALE]"),
            constituent_bits: u("[CONSTITUENT BITS]"),
            record_type_bits: u("[RECORD TYPE BITS]"),
            latitude_scale: u("[LATITUDE SCALE]"),
            latitude_bits: u("[LATITUDE BITS]"),
            longitude_scale: u("[LONGITUDE SCALE]"),
            longitude_bits: u("[LONGITUDE BITS]"),
            record_size_bits: u("[RECORD SIZE BITS]"),
            station_bits: u("[STATION BITS]"),
            level_unit_bits: u("[LEVEL UNIT BITS]"),
            dir_unit_bits: u("[DIRECTION UNIT BITS]"),
            restriction_bits: u("[RESTRICTION BITS]"),
            tzfile_bits: u("[TZFILE BITS]"),
            country_bits: u("[COUNTRY BITS]"),
            datum_bits: u("[DATUM BITS]"),
            legalese_bits: u("[LEGALESE BITS]"),
            datum_offset_bits: u("[DATUM OFFSET BITS]"),
            datum_offset_scale: u("[DATUM OFFSET SCALE]"),
            date_bits: u("[DATE BITS]"),
            months_on_station_bits: u("[MONTHS ON STATION BITS]"),
            confidence_value_bits: u("[CONFIDENCE VALUE BITS]"),
            time_bits: u("[TIME BITS]"),
            direction_bits: u("[DIRECTION BITS]"),
            constituent_size: u("[CONSTITUENT SIZE]"),
            level_unit_size: u("[LEVEL UNIT SIZE]"),
            dir_unit_size: u("[DIRECTION UNIT SIZE]"),
            restriction_size: u("[RESTRICTION SIZE]"),
            tzfile_size: u("[TZFILE SIZE]"),
            country_size: u("[COUNTRY SIZE]"),
            datum_size: u("[DATUM SIZE]"),
            legalese_size: u("[LEGALESE SIZE]"),
            pedigree_bits: u("[PEDIGREE BITS]"),
            pedigree_size: u("[PEDIGREE SIZE]"),
        };
        let major_rev = u("[MAJOR REV]");
        if major_rev > 2 {
            return Err(format!("unsupported TCD major revision {major_rev}"));
        }
        let number_of_records = u("[NUMBER OF RECORDS]") as usize;
        let start_year = num("[START YEAR]") as i32;
        let number_of_years = u("[NUMBER OF YEARS]");
        let constituents = u("[CONSTITUENTS]");
        let level_unit_types = u("[LEVEL UNIT TYPES]") as usize;
        let dir_unit_types = u("[DIRECTION UNIT TYPES]") as usize;

        let mut r = Reader { data: &data, pos: hd.header_size as usize + 4 };
        let level_units = r.strings(level_unit_types, hd.level_unit_size as usize)?;
        let _dir_units = r.strings(dir_unit_types, hd.dir_unit_size as usize)?;
        let _restrictions =
            r.strings_until_end(1usize << hd.restriction_bits, hd.restriction_size as usize)?;
        if major_rev < 2 {
            r.take(hd.pedigree_size as usize * (1usize << hd.pedigree_bits))?;
        }
        let tzfiles = r.strings_until_end(1usize << hd.tzfile_bits, hd.tzfile_size as usize)?;
        let _countries = r.strings_until_end(1usize << hd.country_bits, hd.country_size as usize)?;
        let _datums = r.strings_until_end(1usize << hd.datum_bits, hd.datum_size as usize)?;
        let legaleses = if major_rev < 2 {
            vec!["NULL".to_string()]
        } else {
            r.strings_until_end(1usize << hd.legalese_bits, hd.legalese_size as usize)?
        };
        let constituent_names = r.strings(constituents as usize, hd.constituent_size as usize)?;

        let block = |count: u32, bits: u32| -> u32 {
            if major_rev < 2 {
                (count * bits) / 8 + 1
            } else {
                bits2bytes(count * bits)
            }
        };

        let buf = r.take(block(constituents, hd.speed_bits) as usize)?;
        let mut pos = 0;
        let mut speeds = Vec::with_capacity(constituents as usize);
        for _ in 0..constituents {
            let v = bit_unpack(buf, pos, hd.speed_bits) as i32;
            speeds.push((v as f64 + hd.speed_offset as f64) / hd.speed_scale as f64);
            pos += hd.speed_bits;
        }

        let read_table = |r: &mut Reader, bits: u32, offset: i32, scale: u32| -> Result<Vec<Vec<f32>>, String> {
            let buf = r.take(block(constituents * number_of_years, bits) as usize)?;
            let mut pos = 0;
            let mut table = Vec::with_capacity(constituents as usize);
            for _ in 0..constituents {
                let mut row = Vec::with_capacity(number_of_years as usize);
                for _ in 0..number_of_years {
                    let v = bit_unpack(buf, pos, bits) as i32;
                    row.push((v.wrapping_add(offset)) as f32 / scale as f32);
                    pos += bits;
                }
                table.push(row);
            }
            Ok(table)
        };
        let equilibrium = read_table(&mut r, hd.equilibrium_bits, hd.equilibrium_offset, hd.equilibrium_scale)?;
        let node_factor = read_table(&mut r, hd.node_bits, hd.node_offset, hd.node_scale)?;

        let mut tcd = Tcd {
            version,
            major_rev,
            start_year,
            number_of_years,
            constituents,
            constituent_names,
            speeds,
            equilibrium,
            node_factor,
            level_units,
            tzfiles,
            legaleses,
            records: Vec::with_capacity(number_of_records),
            data: Vec::new(),
            hd,
        };

        let mut address = r.pos;
        for _ in 0..number_of_records {
            if address >= data.len() {
                return Err("TCD file is truncated".into());
            }
            let entry = tcd.unpack_header(&data[address..], address)?;
            address += entry.record_size;
            tcd.records.push(entry);
        }
        tcd.data = data;
        Ok(tcd)
    }

    fn unpack_header(&self, buf: &[u8], address: usize) -> Result<TcdIndexEntry, String> {
        let hd = &self.hd;
        let mut pos = 0;
        let record_size = bit_unpack(buf, pos, hd.record_size_bits) as usize;
        pos += hd.record_size_bits;
        let record_type = bit_unpack(buf, pos, hd.record_type_bits);
        pos += hd.record_type_bits;
        let lat = signed_bit_unpack(buf, pos, hd.latitude_bits);
        pos += hd.latitude_bits;
        let lon = signed_bit_unpack(buf, pos, hd.longitude_bits);
        pos += hd.longitude_bits;
        let tzfile = bit_unpack(buf, pos, hd.tzfile_bits);
        pos += hd.tzfile_bits;
        let limit = &buf[..record_size.min(buf.len())];
        let name = unpack_string(limit, &mut pos);
        let reference_station = signed_bit_unpack(buf, pos, hd.station_bits);
        if record_size == 0 {
            return Err("corrupt TCD record (size 0)".into());
        }
        Ok(TcdIndexEntry {
            address,
            record_size,
            record_type,
            reference_station,
            tzfile,
            latitude: lat as f64 / hd.latitude_scale as f64,
            longitude: lon as f64 / hd.longitude_scale as f64,
            name,
        })
    }

    pub fn find_station(&self, name: &str) -> Option<usize> {
        self.records.iter().position(|r| r.name == name)
    }

    pub fn tzfile(&self, num: u32) -> &str {
        self.tzfiles.get(num as usize).map(|s| s.as_str()).unwrap_or("Unknown")
    }

    pub fn level_unit(&self, num: u32) -> &str {
        self.level_units.get(num as usize).map(|s| s.as_str()).unwrap_or("Unknown")
    }

    pub fn legalese(&self, num: u32) -> &str {
        self.legaleses.get(num as usize).map(|s| s.as_str()).unwrap_or("Unknown")
    }

    pub fn read_record(&self, num: usize) -> Result<TcdRecord, String> {
        let entry = self.records.get(num).ok_or("TCD record number out of range")?;
        let hd = &self.hd;
        let end = (entry.address + entry.record_size).min(self.data.len());
        let buf = &self.data[entry.address..end];
        let mut pos = hd.record_size_bits
            + hd.record_type_bits
            + hd.latitude_bits
            + hd.longitude_bits
            + hd.tzfile_bits;
        let _ = unpack_string(buf, &mut pos);
        pos += hd.station_bits;

        let n = self.constituents as usize;
        let mut rec = TcdRecord {
            record_type: entry.record_type,
            name: entry.name.clone(),
            tzfile: entry.tzfile,
            level_units: 0,
            datum_offset: 0.0,
            zone_offset: 0,
            legalese: None,
            amplitude: vec![0.0; n],
            epoch: vec![0.0; n],
        };

        let skip = |p: &mut u32, bits: u32| *p += bits;
        match self.major_rev {
            0 | 1 => {
                skip(&mut pos, hd.country_bits);
                skip(&mut pos, hd.pedigree_bits);
                let _source = unpack_string(buf, &mut pos);
                skip(&mut pos, hd.restriction_bits);
                let _comments = unpack_string(buf, &mut pos);
                if rec.record_type == 1 {
                    rec.level_units = bit_unpack(buf, pos, hd.level_unit_bits);
                    pos += hd.level_unit_bits;
                }
            }
            _ => {
                skip(&mut pos, hd.country_bits);
                let _source = unpack_string(buf, &mut pos);
                skip(&mut pos, hd.restriction_bits);
                let _comments = unpack_string(buf, &mut pos);
                let _notes = unpack_string(buf, &mut pos);
                rec.legalese = Some(bit_unpack(buf, pos, hd.legalese_bits));
                pos += hd.legalese_bits;
                let _ctx = unpack_string(buf, &mut pos);
                let _id = unpack_string(buf, &mut pos);
                skip(&mut pos, hd.date_bits);
                let _xfields = unpack_string(buf, &mut pos);
                skip(&mut pos, hd.dir_unit_bits);
                skip(&mut pos, hd.direction_bits);
                skip(&mut pos, hd.direction_bits);
                rec.level_units = bit_unpack(buf, pos, hd.level_unit_bits);
                pos += hd.level_unit_bits;
            }
        }
        if rec.record_type != 1 {
            return Ok(rec);
        }
        let datum = signed_bit_unpack(buf, pos, hd.datum_offset_bits);
        rec.datum_offset = datum as f32 / hd.datum_offset_scale as f32;
        pos += hd.datum_offset_bits;
        pos += hd.datum_bits;
        rec.zone_offset = signed_bit_unpack(buf, pos, hd.time_bits);
        pos += hd.time_bits;
        pos += hd.date_bits;
        pos += hd.months_on_station_bits;
        pos += hd.date_bits;
        pos += hd.confidence_value_bits;
        let count = bit_unpack(buf, pos, hd.constituent_bits);
        pos += hd.constituent_bits;
        for _ in 0..count {
            let j = bit_unpack(buf, pos, hd.constituent_bits) as usize;
            pos += hd.constituent_bits;
            let amp = bit_unpack(buf, pos, hd.amplitude_bits) as f32 / hd.amplitude_scale as f32;
            pos += hd.amplitude_bits;
            let ep = bit_unpack(buf, pos, hd.epoch_bits) as f32 / hd.epoch_scale as f32;
            pos += hd.epoch_bits;
            if j < n {
                rec.amplitude[j] = amp;
                rec.epoch[j] = ep;
            }
        }
        Ok(rec)
    }
}
