let m = match &msg { Data::DString(s) if !s.is_empty() => s.clone(), _ => "This test step always fails.".to_string() };
reply_err(&m)
