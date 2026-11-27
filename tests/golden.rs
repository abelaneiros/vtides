use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    let mut have = false;
    for c in s.chars() {
        match c {
            '"' => {
                in_quote = !in_quote;
                have = true;
            }
            c if c.is_whitespace() && !in_quote => {
                if have {
                    out.push(std::mem::take(&mut cur));
                    have = false;
                }
            }
            c => {
                cur.push(c);
                have = true;
            }
        }
    }
    if have {
        out.push(cur);
    }
    out
}

fn run_vtides(work: &Path, args: &[String]) -> (String, String, i32) {
    let out_file = work.join("out.txt");
    let _ = fs::remove_file(&out_file);
    let output = Command::new(env!("CARGO_BIN_EXE_vtides"))
        .args(args)
        .arg("-textfile")
        .arg(&out_file)
        .current_dir(work)
        .env("TZ", "UTC")
        .env("VTIDES_DATA_DIR", root().join("assets"))
        .env_remove("LOCATION")
        .env_remove("HFILE")
        .output()
        .expect("run vtides");
    let text = fs::read_to_string(&out_file).unwrap_or_default();
    (
        text,
        String::from_utf8_lossy(&output.stderr).into_owned(),
        output.status.code().unwrap_or(-1),
    )
}

fn work_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vtides-test-{}-{}", std::process::id(), name));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn golden_outputs_match_wxtide32() {
    let fixtures = root().join("tests/fixtures");
    let cases = fs::read_to_string(fixtures.join("cases.txt")).expect("cases.txt");
    let work = work_dir("golden");
    let mut failures = Vec::new();
    let mut count = 0;
    for line in cases.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, args) = line.split_once('\t').expect("tab separated case");
        let expected_path = fixtures.join(format!("{name}.txt"));
        let Ok(expected) = fs::read_to_string(&expected_path) else {
            failures.push(format!("{name}: missing fixture {}", expected_path.display()));
            continue;
        };
        count += 1;
        let (actual, stderr, code) = run_vtides(&work, &split_args(args));
        if actual != expected {
            let exp: Vec<&str> = expected.lines().collect();
            let act: Vec<&str> = actual.lines().collect();
            let first = (0..exp.len().max(act.len()))
                .find(|&i| exp.get(i) != act.get(i))
                .unwrap_or(0);
            failures.push(format!(
                "{name} (exit {code}): first difference at line {}\n  expected: {:?}\n  actual:   {:?}\n  stderr: {}",
                first + 1,
                exp.get(first),
                act.get(first),
                stderr.trim()
            ));
        }
    }
    let _ = fs::remove_dir_all(&work);
    assert!(count > 0, "no golden cases found");
    assert!(failures.is_empty(), "{} of {} golden cases failed:\n{}", failures.len(), count, failures.join("\n"));
}

#[test]
fn unknown_station_is_an_error() {
    let work = work_dir("unknown");
    let (_, stderr, code) = run_vtides(&work, &split_args("-nowarn -location \"Nowhere At All\" -text 1"));
    let _ = fs::remove_dir_all(&work);
    assert_eq!(code, 1);
    assert!(stderr.contains("is not listed"), "{stderr}");
}

#[test]
fn subordinate_station_without_hfile() {
    let work = work_dir("sub");
    let args = "-nowarn -utc -location \"Key West, south side, Hawk Channel, Florida\" -gstart 2024:07:01:00:00 -text 3";
    let (actual, stderr, code) = run_vtides(&work, &split_args(args));
    let _ = fs::remove_dir_all(&work);
    assert_eq!(code, 0, "{stderr}");
    let expected = fs::read_to_string(root().join("tests/fixtures/keywest_sub.txt")).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn gui_only_switches_warn() {
    let work = work_dir("gui");
    let args = "-nowarn -utc -moon -bgday rgb:ff/ff/80 -location \"Baltimore (Fort McHenry), Maryland\" -gstart 2024:07:01:00:00 -text 1";
    let (actual, stderr, code) = run_vtides(&work, &split_args(args));
    let _ = fs::remove_dir_all(&work);
    assert_eq!(code, 0);
    assert!(stderr.contains("-moon -bgday"), "{stderr}");
    assert!(actual.starts_with("Baltimore (Fort McHenry), Maryland\n"));
}

#[test]
fn config_file_is_read_and_command_line_overrides() {
    let work = work_dir("cfg");
    fs::write(
        work.join("vtides.cfg"),
        "-location \"Aden, Yemen\"  # comment\n-utc\n-weekday\n",
    )
    .unwrap();
    let (actual, _, code) = run_vtides(&work, &split_args("-nowarn -gstart 2024:07:01:00:00 -text 1"));
    assert_eq!(code, 0);
    assert!(actual.starts_with("Aden, Yemen\n"), "{actual}");
    assert!(actual.contains("Monday Mon 2024-07-01"), "{actual}");
    let (actual, _, _) = run_vtides(
        &work,
        &split_args("-nowarn -location \"Baltimore (Fort McHenry), Maryland\" -gstart 2024:07:01:00:00 -text 1"),
    );
    let _ = fs::remove_dir_all(&work);
    assert!(actual.starts_with("Baltimore (Fort McHenry), Maryland\n"), "{actual}");
}

#[test]
fn version_and_help() {
    let out = Command::new(env!("CARGO_BIN_EXE_vtides")).arg("-version").output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.starts_with(&format!("vtides {}", env!("CARGO_PKG_VERSION"))), "{s}");
    let out = Command::new(env!("CARGO_BIN_EXE_vtides")).arg("-help").output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("Usage:\nvtides"));
    assert_eq!(out.status.code(), Some(0));
    let out = Command::new(env!("CARGO_BIN_EXE_vtides")).arg("-bogus").output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("ERROR: I do not know what switch [-bogus] means."));
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn year_outside_data_is_reported() {
    let work = work_dir("year");
    let args = "-nowarn -utc -location \"Baltimore (Fort McHenry), Maryland\" -gstart 2050:01:01:00:00 -text 1";
    let (_, stderr, code) = run_vtides(&work, &split_args(args));
    let _ = fs::remove_dir_all(&work);
    assert_eq!(code, 2);
    assert!(stderr.contains("MISSINGYEAR") && stderr.contains("1970 through 2037"), "{stderr}");
}
