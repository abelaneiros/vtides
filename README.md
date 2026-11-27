# vtides

vtides is a command line tide and tidal current predictor for Windows and
Linux. It is a fork of **WXTide32 4.7** by Michael Hopper
(<http://WXTide32.com>), which is based on **XTide 1.6.2** by David Flater
(<http://www.flaterco.com/xtide/>). The tide engine and the text outputs of
WXTide32 were ported from C to Rust. The results match those of the original
program.

```
*** DO NOT RELY ON THE PREDICTIONS OF THIS PROGRAM FOR DECISIONS THAT CAN ***
***      RESULT IN HARM TO ANYONE OR ANYTHING.  REALLY.  I MEAN IT.       ***
```

Version 1.0.0 is a command line program. The graphical interface of WXTide32
(clock, graphs, locator map, dialogs) is not part of this version.

## Credits

- WXTide32 4.7, Copyright (C) 1998-2007 Michael Hopper. The original program,
  source code and help are available at <http://WXTide32.com>.
- XTide, Copyright (C) 1996-1997 David Flater, with Jef Poskanzer, Jack
  Greenbaum, Rob Miracle, Geoff Kuenning, Dale DePriest, Paul Roberts, Alex
  Jones, Jeff Dairiki, Dean Pentcheff and Eric Rosen.
- libtcd by Jan C. Depner (public domain), sun and moon algorithms by John
  Thorstensen (skycalc), and subordinate station data from Hans Pieper's
  Tide 2.4.
- vtides port to Rust, Copyright (C) 2026 Abel ANEIROS.

The full list is in [AUTHORS](AUTHORS). The modification notice required by
the GPL is in [NOTICE](NOTICE).

## License

vtides is free software: you can redistribute it and/or modify it under the
terms of the GNU General Public License as published by the Free Software
Foundation, either version 2 of the License, or (at your option) any later
version. See [COPYING](COPYING). Each Windows release zip includes
`vtides-<version>-src.zip`, the complete source code of that release.

## Usage

```
vtides -location "Baltimore (Fort McHenry), Maryland" -text 3
vtides -location "Annapolis" -calen 2 -gstart 2025:01:01:00:00
vtides -location "The Race, Long Island Sound, New York Current" -banner -text 40
vtides -nearest -76.2900 39.1600 -incremental 30 -numdays 1 -csv -textfile out.csv
vtides -list 2
vtides -help
```

Output modes:

| Switch | Output |
| --- | --- |
| `-text [N]` | Daily list of high and low tides for N days (default 21). This is the default output. |
| `-calen [N]` | Calendar of N months of tides. |
| `-incremental [minutes]` | Tide level every N minutes, for `-numdays` days. |
| `-banner` | Sideways ASCII tide graph (`-text N` sets the number of lines). |
| `-textascii [N]` | ASCII tide graph (add `-graph` for a two-day graph). |
| `-csv` | Comma separated output for `-text` and `-incremental`. |
| `-stats YYYY:MM:DD:HH:MM` | Statistics from `-gstart` to this time. |
| `-raw YYYY:MM:DD:HH:MM [HH:MM]` | Raw levels from `-gstart` to this time. |
| `-list [N]` | List all stations in the index (`N=2` for decimal degrees). |
| `-check YYYY` | Check the equilibrium arguments of a year. |

`vtides -help` lists every switch. The switches are the same as in WXTide32
and are described in [docs/help.md](docs/help.md) (section "Command Line
Switches"), which is converted from the WXTide32 help file.

Time zones: timestamps use the computer's time zone by default. `-utc` uses
UTC, `-tz -5:00` a fixed offset, `-tz America/New_York` any IANA time zone,
and `-loctz` the time zone of the station. The rules come from the IANA time
zone database (crate `chrono-tz`).

## Configuration

vtides reads `vtides.cfg` from the current directory, or from the directory
of the executable. If there is no `vtides.cfg`, it reads `WXTide32.cfg`, so an
existing WXTide32 configuration keeps working. The file contains the same
switches as the command line, `#` starts a comment, and the command line is
read after the file. If the first argument is a `.cfg` or `.wxt` file, that
file is used instead. Switches that only apply to the WXTide32 graphical
interface (colours, fonts, window sizes, map, moon pictures, ...) are accepted
and ignored with a warning.

The data files (`harmonics-2004-06-14.tcd`, `harmonic.idx`, `harm_msc`) are
searched for in the current directory, then the directory of the executable,
then the directory of the first data file found, and finally the directory
named by the `VTIDES_DATA_DIR` environment variable. The environment
variables `LOCATION` and `HFILE` work as in WXTide32.

## Differences from WXTide32 4.7

- No graphical interface, setup program or WinHelp files. The help is in
  `docs/help.md`.
- Subordinate stations listed in `harmonic.idx` work without `-hfile`.
- Dates are not limited to 1970-2038. The limit is the range of years in the
  harmonics file (1970-2037 for the bundled data). Dates outside it give a
  clear error.
- Time zones use the IANA rules. POSIX `PATCHTZ` rules in the index are not
  supported. For a station without a time zone, `-loctz` uses the station
  meridian as a fixed offset.
- Text output uses LF line endings and UTF-8. Errors and warnings go to
  standard error and set a non-zero exit code.
- `-ps` (PostScript) and `-bmp` are not available.

## Building

```
cargo build --release          # Linux: target/release/vtides
cargo test                     # unit tests and golden tests
```

The Windows release is built with `scripts/release.sh`. It runs on a branch
named after the version (for example `1.0.0`) and needs
[`cross`](https://github.com/cross-rs/cross) and Docker. The script runs the
tests, builds `vtides.exe` with Windows version information, and writes
`releases/vtides-<version>-windows-x64.zip`. `scripts/version.sh X.Y.Z` changes
the version in `Cargo.toml` and commits it.

Project layout:

```
Cargo.toml  build.rs
src/        Rust sources (TCD reader, harmonic engine, station index, time, CLI)
assets/     data files, default vtides.cfg, Windows icon
docs/       help converted from WXTide32.rtf
scripts/    version.sh, release.sh
tests/      golden tests against outputs of the original wxtide32.exe
releases/   one portable Windows zip per version
```

### Golden tests

`tests/fixtures/` holds outputs of the original `wxtide32.exe` for the cases
in `tests/fixtures/cases.txt`. The fixtures were produced by
`tests/golden/generate.sh`, which runs the original program under Wine in
Docker with `TZ=UTC`. `cargo test` runs the same cases with vtides and
compares the outputs.
