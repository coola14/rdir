use std::io;
use std::fs;
use std::fmt;
use std::env;

struct DirectorySummary {
    root_dir: String,
    path_index: Vec<String>,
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

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let root_dir = args.get(1).map(|s| s.as_str()).unwrap_or("test_dir");

    let path_index = scan(root_dir)?;
    let summary = DirectorySummary {
        root_dir: root_dir.to_string(),
        path_index,
    };
    println!("{}", summary);

    Ok(())
}      

