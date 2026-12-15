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
