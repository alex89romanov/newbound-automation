use ndata::dataobject::DataObject;
use std::io::Write;
use std::path::{Path, PathBuf};
use crate::automations::engine::files::*;
use crate::automations::actions::browse::flat_ok;

fn same_file(p: &Path, abs: &Option<PathBuf>) -> bool {
    match abs { Some(a) => std::fs::canonicalize(p).map(|c| &c == a).unwrap_or(false), None => false }
}

/// Zips `src` (a folder) into `dest` (a new file). Returns (files, links skipped).
pub fn zip_folder(src: &Path, dest: &Path) -> Result<(u64, u64), String> {
    if !src.is_dir() {
        return Err(format!("{} isn't a folder on this machine.", src.display()));
    }
    match dest.parent() {
        Some(p) if !p.as_os_str().is_empty() && !p.is_dir() =>
            return Err(format!("The folder for the zip file ({}) doesn't exist.", p.display())),
        _ => {}
    }
    if dest.exists() {
        return Err(format!("{} already exists. Pick another name.", dest.display()));
    }
    let tmp = dest.with_extension("zip.part");
    let file = std::fs::File::create(&tmp).map_err(|e| format!("Can't write {}: {}.", dest.display(), e))?;
    let mut zw = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let (mut files, mut skipped) = (0u64, 0u64);
    let dest_abs = std::fs::canonicalize(dest.parent().unwrap_or(Path::new("."))).ok().map(|p| p.join(dest.file_name().unwrap_or_default()));
    let tmp_abs = std::fs::canonicalize(&tmp).ok();
    let mut stack: Vec<PathBuf> = vec![src.to_path_buf()];
    let fail = |e: String, tmp: &Path| -> String { let _ = std::fs::remove_file(tmp); e };
    while let Some(dir) = stack.pop() {
        let rd = std::fs::read_dir(&dir).map_err(|e| fail(format!("Can't read {}: {}.", dir.display(), e), &tmp))?;
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            let ft = match e.file_type() { Ok(t) => t, Err(_) => { skipped += 1; continue; } };
            if ft.is_symlink() { skipped += 1; continue; }
            if same_file(&p, &tmp_abs) || Some(p.clone()) == dest_abs { continue; }
            let rel = p.strip_prefix(src).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            if ft.is_dir() {
                zw.add_directory(format!("{}/", rel), opts).map_err(|e| fail(format!("Can't write the zip: {}.", e), &tmp))?;
                stack.push(p);
            } else if ft.is_file() {
                zw.start_file(rel, opts).map_err(|e| fail(format!("Can't write the zip: {}.", e), &tmp))?;
                let mut f = std::fs::File::open(&p).map_err(|e| fail(format!("Can't read {}: {}.", p.display(), e), &tmp))?;
                std::io::copy(&mut f, &mut zw).map_err(|e| fail(format!("Can't write the zip: {}.", e), &tmp))?;
                files += 1;
            } else {
                skipped += 1;
            }
        }
    }
    let mut out = zw.finish().map_err(|e| fail(format!("Can't finish the zip: {}.", e), &tmp))?;
    out.flush().map_err(|e| fail(format!("Can't finish the zip: {}.", e), &tmp))?;
    drop(out);
    std::fs::rename(&tmp, dest).map_err(|e| fail(format!("Can't write {}: {}.", dest.display(), e), &tmp))?;
    Ok((files, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zips_a_folder_and_refuses_what_it_should() {
        let d = std::env::temp_dir().join(format!("au-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src/sub")).unwrap();
        std::fs::write(d.join("src/a.txt"), b"hello").unwrap();
        std::fs::write(d.join("src/sub/b.txt"), b"world").unwrap();
        let dest = d.join("out.zip");
        let (files, _) = zip_folder(&d.join("src"), &dest).unwrap();
        assert_eq!(files, 2);
        let mut z = zip::ZipArchive::new(std::fs::File::open(&dest).unwrap()).unwrap();
        assert!(z.by_name("a.txt").is_ok() && z.by_name("sub/b.txt").is_ok());
        assert!(zip_folder(&d.join("src"), &dest).unwrap_err().contains("already exists"));
        assert!(zip_folder(&d.join("nope"), &d.join("x.zip")).unwrap_err().contains("isn't a folder"));
        assert!(zip_folder(&d.join("src"), &d.join("missing/x.zip")).unwrap_err().contains("doesn't exist"));
        // Zipping into the folder itself doesn't swallow its own output.
        let (files, _) = zip_folder(&d.join("src"), &d.join("src/self.zip")).unwrap();
        assert_eq!(files, 2);
        let _ = std::fs::remove_dir_all(&d);
    }
}

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["srcdir", "destfile"], || {
        let arg_0: String = o.get_string("srcdir");
        let arg_1: String = o.get_string("destfile");
        zip(arg_0, arg_1)
    })
}

pub fn zip(srcdir: String, destfile: String) -> DataObject {
let s = srcdir.trim().to_string();
let d = destfile.trim().to_string();
if s.is_empty() || d.is_empty() {
    return reply_err("Give the folder to zip and the zip file to write.");
}
let dest = Path::new(&d);
if !dest.is_absolute() {
    return reply_err("The zip file needs a full path, such as /home/me/Backups/docs.zip.");
}
match zip_folder(Path::new(&s), dest) {
    Ok((files, skipped)) => {
        let mut o = DataObject::new();
        o.put_boolean("ok", true);
        o.put_string("path", &d);
        o.put_int("bytes", std::fs::metadata(dest).map(|m| m.len() as i64).unwrap_or(0));
        o.put_int("files", files as i64);
        o.put_int("skipped", skipped as i64);
        flat_ok(o)
    }
    Err(e) => reply_err(&e),
}

}
