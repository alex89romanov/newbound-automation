let rec = match &automation {
    Data::DObject(r) => DataObject::get(*r).deep_copy(),
    Data::DString(x) if !x.trim().is_empty() => match DataObject::try_from_string(x) {
        Ok(o) => o,
        Err(_) => return reply_err("The automation must be a JSON object."),
    },
    _ => return reply_err("The automation must be a JSON object."),
};
let (sentence, parts) = describe_record(&rec);
let mut o = DataObject::new();
o.put_string("sentence", &sentence);
o.put_array("parts", parts);
reply_obj(o)
