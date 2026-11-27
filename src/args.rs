use std::fs;
use std::path::{Path, PathBuf};

use crate::state::barf;
use crate::util::latin1;

pub const MAXARGLEN: usize = 256;

#[derive(Default)]
pub struct ArgStack {
    args: Vec<String>,
}

impl ArgStack {
    pub fn push_front_all(&mut self, list: Vec<String>) {
        for a in list.into_iter().rev() {
            self.args.push(a);
        }
    }

    pub fn pop(&mut self) -> Option<String> {
        self.args.pop()
    }

    pub fn peek(&self) -> Option<&str> {
        self.args.last().map(|s| s.as_str())
    }

    pub fn dataarg(&self) -> bool {
        match self.peek() {
            Some(a) => a.chars().all(|c| "0123456789+-*x.:".contains(c)) && a != "-24",
            None => false,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.args.is_empty()
    }
}

pub fn parse_config_text(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let n = chars.len();
    loop {
        let t;
        loop {
            while i < n && chars[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= n {
                return out;
            }
            let c = chars[i];
            i += 1;
            if c == '#' {
                while i < n {
                    let d = chars[i];
                    i += 1;
                    if d == '\n' || d == '\r' {
                        break;
                    }
                }
            } else {
                t = c;
                break;
            }
        }
        let isdelim = t == '"';
        let mut arg = String::new();
        if !isdelim {
            arg.push(t);
        }
        while i < n {
            let c = chars[i];
            i += 1;
            if ((c == '"' || c == '\n') && isdelim) || (c.is_ascii_whitespace() && !isdelim) || (c == '#' && !isdelim) {
                if c == '#' && !isdelim {
                    while i < n {
                        let d = chars[i];
                        if d == '\n' || d == '\r' {
                            break;
                        }
                        i += 1;
                    }
                }
                break;
            }
            arg.push(c);
            if arg.len() >= MAXARGLEN {
                barf("Tidelib Fatal Error:  ARGERR\nArgument too long.");
            }
        }
        out.push(arg);
    }
}

pub fn read_config_file(path: &Path, testconfig: bool) -> Option<Vec<String>> {
    let text = if path.as_os_str() == "-" {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s).ok()?;
        s
    } else {
        let bytes = fs::read(path).ok()?;
        match String::from_utf8(bytes.clone()) {
            Ok(s) => s,
            Err(_) => latin1(&bytes),
        }
    };
    let args = parse_config_text(&text);
    if testconfig && args.iter().any(|a| a == "-config") {
        eprintln!("arglib:  -config only allowed on command line");
        std::process::exit(255);
    }
    Some(args)
}

pub struct FileSearch {
    pub program_dir: Option<PathBuf>,
    pub alternate_dir: Option<PathBuf>,
    pub data_dir: Option<PathBuf>,
}

impl FileSearch {
    pub fn new() -> FileSearch {
        let program_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
        let data_dir = std::env::var_os("VTIDES_DATA_DIR").map(PathBuf::from);
        FileSearch { program_dir, alternate_dir: None, data_dir }
    }

    fn exists_ci(path: &Path) -> Option<PathBuf> {
        if path.is_file() {
            return Some(path.to_path_buf());
        }
        let name = path.file_name()?.to_string_lossy().to_lowercase();
        let dir = match path.parent() {
            Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
            _ => PathBuf::from("."),
        };
        let rd = fs::read_dir(&dir).ok()?;
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().to_lowercase() == name && e.path().is_file() {
                return Some(if path.parent().map(|d| d.as_os_str().is_empty()).unwrap_or(true) {
                    PathBuf::from(e.file_name())
                } else {
                    e.path()
                });
            }
        }
        None
    }

    pub fn find_config(&self, name: &str) -> Option<String> {
        if let Some(found) = Self::exists_ci(Path::new(name)) {
            return Some(found.to_string_lossy().into_owned());
        }
        let dir = self.program_dir.as_ref()?;
        Self::exists_ci(&dir.join(name)).map(|p| p.to_string_lossy().into_owned())
    }

    pub fn check_file_path(&mut self, filename: &str) -> (String, bool) {
        let p = Path::new(filename);
        if let Some(found) = Self::exists_ci(p) {
            if self.alternate_dir.is_none() {
                let abs = fs::canonicalize(&found).unwrap_or(found.clone());
                self.alternate_dir = abs.parent().map(|d| d.to_path_buf());
            }
            return (found.to_string_lossy().into_owned(), true);
        }
        if p.is_relative() {
            let dirs = [self.program_dir.clone(), self.alternate_dir.clone(), self.data_dir.clone()];
            for d in dirs.into_iter().flatten() {
                if let Some(found) = Self::exists_ci(&d.join(p)) {
                    return (found.to_string_lossy().into_owned(), true);
                }
            }
        }
        (filename.to_string(), false)
    }
}

impl Default for FileSearch {
    fn default() -> Self {
        FileSearch::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_tokens() {
        let t = " -autokt   # comment\n -location \"St. Petersburg\"  # x\n-hinc # [N]\n-SectionStart 0 \"HAIRY\"\n";
        assert_eq!(
            parse_config_text(t),
            vec!["-autokt", "-location", "St. Petersburg", "-hinc", "-SectionStart", "0", "HAIRY"]
        );
    }

    #[test]
    fn dataarg_rules() {
        let mut s = ArgStack::default();
        s.push_front_all(vec!["x1.07".into(), "-24".into(), "-0.5".into()]);
        assert!(s.dataarg());
        s.pop();
        assert!(!s.dataarg());
        s.pop();
        assert!(s.dataarg());
    }
}
