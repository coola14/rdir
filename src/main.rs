use std::time;
use std::io;
use std::fs;
use std::fmt;
use std::env;
use std::path;
use std::ffi::OsString;

struct DirectorySummary {
    root_dir: String,
    files: Vec<String>,
}

#[derive(Debug)]
struct FileStat {
    name: OsString,
    size: u64,
    is_file: bool,
    read_only: bool,
    modified: time::SystemTime,
}
impl FileStat {
    fn print(&self) {
        println!(
        "
        Name:           {}\n
        Size:           {}\n
        File:           {}\n
        Read Only:      {}\n
        Modified:       {:#?}
        ", 
        self.name.to_string_lossy(), 
        self.size, 
        self.is_file, 
        self.read_only, 
        self.modified);
    }

}

fn scan(root_dir: &str) -> io::Result<Vec<String>> {
    if root_dir == "" {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "please specify a directory name"));
    }

    let mut f = Vec::new();
    for entry in fs::read_dir(root_dir)? {
        let path = entry?.path();
        if path.is_dir() {
            f.extend(scan(&path.to_string_lossy())?);
        } else {
            f.push(path.to_string_lossy().to_string());
        }
    }
    Ok(f)
}

fn stat_selected(target: path::PathBuf) -> io::Result<FileStat> {
    if target.as_os_str().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "empty path argument supplied"));
    }
    env::set_current_dir("queue")?;
    let m = fs::metadata(&target)?;
    let name = target.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "path has no file name")
    })?.to_os_string();

    let size = m.len();
    let is_file = m.file_type().is_file();
    let read_only = m.permissions().readonly();
    let modified = m.modified()?;

    Ok(FileStat{
        name, 
        size,
        is_file,
        read_only,
        modified,
    })
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let root_dir = args.get(1).map(|s| s.to_string()).unwrap_or("queue".to_string());

    let files= scan(root_dir.as_str())?;
    let d = DirectorySummary{
        root_dir,
        files,
    };
    println!("Dir: {}\nFiles {:#?}", d.root_dir, d.files);
    let sblock = stat_selected(path::PathBuf::from("one.two"))?; 
    sblock.print();

    Ok(())
}      


#[cfg(test)]
mod tests {
    use super::*;
    use io::ErrorKind;

    #[test]
    fn stat_invalid_name() {
        let err = stat_selected(path::PathBuf::from("test")).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);
    }   
    #[test]
    fn stat_correct_name_wrong_index() -> () {
        let result = stat_selected(path::PathBuf::from("real.txt"));
        assert!(result.is_err());
    }
    #[test]
    fn scan_invalid_dir() {
        let result = scan("../../").unwrap_or(Vec::new());
        assert_eq!(result, Vec::<String>::new());
    }
}

