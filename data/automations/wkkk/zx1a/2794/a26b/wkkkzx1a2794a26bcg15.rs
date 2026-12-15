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
