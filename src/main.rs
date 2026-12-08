use std::time;
use std::io;
use std::fs;
use std::fmt;
use std::env;

struct DirectorySummary {
    root_dir: String,
    path_index: Vec<String>,
}

#[derive(Debug)]
struct FileStat {
    fname: String,
    size: u64,
    is_file: bool,
    read_only: bool,
    created: time::SystemTime,

}
impl FileStat {
    fn print(&self) -> io::Result<()> {
        println!(
        "
        Name:           {}\n
        Size:           {}\n
        Type:           {}\n
        Permissions:    {}\n
        Created:        {:#?}
        ", 
        self.fname, 
        self.size, 
        self.is_file, 
        self.read_only, 
        self.created);
        Ok(())
    }

}

impl fmt::Display for DirectorySummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Root:         {}", self.root_dir)?;
        writeln!(f, "Total items:  {}\n", self.path_index.len())?;
        for (i, p) in self.path_index.iter().enumerate() {
            writeln!(f, "{:>4}  {}", i + 1, p)?;
        }
        Ok(())
    }
}

fn scan(root_dir: &str) -> io::Result<Vec<String>> {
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

fn stat_selected(fname: String, path_index: &[String]) -> io::Result<FileStat> {
    if !path_index.contains(&fname) {
        return Err(io::Error::new(io::ErrorKind::NotFound, "not found"));
    }
    let m = fs::metadata(&fname)?;
    let size = m.len();
    let is_file = m.file_type().is_file();
    let read_only = m.permissions().readonly();
    let created = m.created()?;

    Ok(FileStat{
        fname, 
        size,
        is_file,
        read_only,
        created,
    })
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let root_dir = args.get(1).map(|s| s.as_str()).unwrap_or("queue");

    let path_index = scan(root_dir)?;
    let fstat = stat_selected("mhelpehp".to_string(), &path_index)?;
    fstat.print()?;
    let summary = DirectorySummary {
        root_dir: root_dir.to_string(),
        path_index,
    };
    println!("{}", summary);

    Ok(())
}      


#[cfg(test)]
mod tests {
    use super::*;
    use io::ErrorKind;

    #[test]
    fn stat_invalid_name() {
        let err = stat_selected("bad".to_string(), &["other.txt".to_string()]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);
    }   
    #[test]
    fn stat_correct_name_wrong_index() -> () {
        let result = stat_selected("real.txt".to_string(), &["other.txt".to_string()]);
        assert!(result.is_err());
    }
}

