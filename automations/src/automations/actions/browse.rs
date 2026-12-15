use ndata::dataobject::DataObject;
use ndata::dataarray::DataArray;
use ndata::data::Data;
use std::path::{Path, PathBuf};
use crate::automations::engine::files::*;

/// A FLAT step reply: the fields at the top level, where a template reads
/// them as steps.<id>.output.<field>.
pub fn flat_ok(mut o: DataObject) -> DataObject {
    o.put_string("status", "ok");
    o
}

/// At most this many entries per folder.
pub const BROWSE_LIMIT: usize = 500;

/// The user's home folder, on any OS.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).filter(|p| p.is_dir())
}

/// Where a folder picker starts: home, then drives (Windows) or the root
/// and mounted volumes (macOS /Volumes, Linux /media, /run/media, /mnt).
pub fn places() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    if let Some(h) = home_dir() {
        out.push(("Home".to_string(), h));
    }
    if cfg!(windows) {
        for l in b'A'..=b'Z' {
            let p = PathBuf::from(format!("{}:\\", l as char));
            if p.is_dir() {
                out.push((format!("{}:", l as char), p));
            }
        }
    } else {
        out.push(("This computer (/)".to_string(), PathBuf::from("/")));
        let user = std::env::var("USER").unwrap_or_default();
        let mut roots = vec![PathBuf::from("/Volumes"), PathBuf::from("/mnt")];
        if !user.is_empty() {
            roots.push(PathBuf::from("/media").join(&user));
            roots.push(PathBuf::from("/run/media").join(&user));
        }
        for r in roots {
            if let Ok(rd) = std::fs::read_dir(&r) {
                let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
                v.sort();
                for p in v {
                    let n = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    out.push((n, p));
                }
            }
        }
    }
    out
}

/// An io error as words a person understands.
pub fn io_words(e: &std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::NotFound => "it doesn't exist",
        std::io::ErrorKind::PermissionDenied => "this machine doesn't allow it",
        _ => "it couldn't be read",
    }
}

fn entry(name: &str, path: &Path) -> DataObject {
    let mut o = DataObject::new();
    o.put_string("name", name);
    o.put_string("path", &path.to_string_lossy());
    o
}

/// The listing of one folder (sorted, hidden entries left out, cut at `limit`).
pub fn list_folder(dir: &Path, limit: usize) -> Result<DataObject, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("Can't open {}: {}.", dir.display(), io_words(&e)))?;
    let mut folders: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<(String, PathBuf, u64)> = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let p = e.path();
        match std::fs::metadata(&p) {
            Ok(m) if m.is_dir() => folders.push((name, p)),
            Ok(m) => files.push((name, p, m.len())),
            Err(_) => {}
        }
    }
    folders.sort_by_key(|f| f.0.to_lowercase());
    files.sort_by_key(|f| f.0.to_lowercase());
    let mut fo = DataArray::new();
    let mut fi = DataArray::new();
    let mut n = 0;
    let total = folders.len() + files.len();
    for (name, p) in &folders {
        if n == limit { break; }
        fo.push_object(entry(name, p));
        n += 1;
    }
    for (name, p, size) in &files {
        if n == limit { break; }
        let mut o = entry(name, p);
        o.put_int("size", *size as i64);
        fi.push_object(o);
        n += 1;
    }
    let mut o = DataObject::new();
    o.put_string("path", &dir.to_string_lossy());
    match dir.parent() {
        Some(p) => o.put_string("parent", &p.to_string_lossy()),
        None => o.put_string("parent", ""),
    }
    o.put_array("folders", fo);
    o.put_array("files", fi);
    o.put_boolean("more", total > limit);
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn init() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| { ndata::init(); });
    }
    #[test]
    fn lists_folders_first_sorted_and_cuts() {
        init();
        let d = std::env::temp_dir().join(format!("au-browse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("b-folder")).unwrap();
        std::fs::create_dir_all(d.join("A-folder")).unwrap();
        std::fs::write(d.join("z.txt"), b"hi").unwrap();
        std::fs::write(d.join(".hidden"), b"x").unwrap();
        let o = list_folder(&d, 500).unwrap();
        let f = o.get_array("folders");
        assert_eq!(f.get_object(0).get_string("name"), "A-folder");
        assert_eq!(f.get_object(1).get_string("name"), "b-folder");
        assert_eq!(o.get_array("files").len(), 1);
        assert_eq!(o.get_array("files").get_object(0).get_int("size"), 2);
        assert!(!o.get_boolean("more"));
        let cut = list_folder(&d, 2).unwrap();
        assert!(cut.get_boolean("more"));
        assert_eq!(cut.get_array("files").len(), 0);
        assert!(list_folder(&d.join("nope"), 5).unwrap_err().contains("doesn't exist"));
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn places_start_with_home_when_there_is_one() {
        init();
        let p = places();
        if home_dir().is_some() { assert_eq!(p[0].0, "Home"); }
        assert!(!p.is_empty());
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["path"], || {
        let arg_0: Data = o.get_property("path");
        browse(arg_0)
    })
}

pub fn browse(path: Data) -> DataObject {
let p = match &path {
    Data::DString(s) => s.trim().to_string(),
    Data::DNull => String::new(),
    _ => return reply_err("The path must be text."),
};
if p.is_empty() {
    let mut fo = DataArray::new();
    for (name, path) in places() {
        let mut o = DataObject::new();
        o.put_string("name", &name);
        o.put_string("path", &path.to_string_lossy());
        fo.push_object(o);
    }
    let mut o = DataObject::new();
    o.put_string("path", "");
    o.put_null("parent");
    o.put_array("folders", fo);
    o.put_array("files", DataArray::new());
    o.put_boolean("more", false);
    o.put_boolean("places", true);
    return flat_ok(o);
}
let dir = Path::new(&p);
if !dir.is_dir() {
    return reply_err(&format!("{} isn't a folder on this machine.", p));
}
match list_folder(dir, BROWSE_LIMIT) {
    Ok(o) => flat_ok(o),
    Err(e) => reply_err(&e),
}

}
