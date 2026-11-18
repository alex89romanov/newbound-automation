let text = |d: &Data| match d {
    Data::DString(s) => s.clone(),
    _ => String::new(),
};
let (ok, msg) = crate::automations::mcp::client::oauth_finish(&text(&code), &text(&state), &text(&error), &text(&iss), &nn_sessionid);
crate::automations::mcp::client::oauth_page(ok, &msg)
