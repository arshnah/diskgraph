use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub children: Vec<Entry>,
}

pub fn scan(root: &Path) -> Entry {
    let meta = fs::symlink_metadata(root);
    let is_dir = meta
        .map(|m| m.is_dir() && !m.file_type().is_symlink())
        .unwrap_or(false);
    build(root, is_dir)
}

fn build(path: &Path, is_dir: bool) -> Entry {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());

    if !is_dir {
        let size = fs::symlink_metadata(path).map(|m| m.len()).unwrap_or(0);
        return Entry {
            name,
            path: path.to_path_buf(),
            is_dir: false,
            size,
            children: Vec::new(),
        };
    }

    let entries: Vec<(PathBuf, bool)> = match fs::read_dir(path) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let ft = e.file_type().ok()?;
                if ft.is_symlink() {
                    return None;
                }
                Some((e.path(), ft.is_dir()))
            })
            .collect(),
        Err(_) => Vec::new(),
    };

    let mut children: Vec<Entry> = if entries.len() > 8 {
        use rayon::prelude::*;
        entries.into_par_iter().map(|(p, d)| build(&p, d)).collect()
    } else {
        entries.into_iter().map(|(p, d)| build(&p, d)).collect()
    };

    children.sort_by_key(|b| std::cmp::Reverse(b.size));
    let size = children.iter().map(|c| c.size).sum();

    Entry {
        name,
        path: path.to_path_buf(),
        is_dir: true,
        size,
        children,
    }
}

pub fn human_size(n: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut f = n as f64;
    let mut i = 0;
    while f >= 1024.0 && i < units.len() - 1 {
        f /= 1024.0;
        i += 1;
    }
    format!("{:.1}{}", f, units[i])
}
