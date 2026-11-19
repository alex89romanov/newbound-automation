// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod test_http;
pub mod request;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    cmds.push(("oixvgk1a1f034460eo2b".to_string(), request::execute, "".to_string()));
    cmds.push(("mxnium1a1f0346b4ex30".to_string(), test_http::execute, "".to_string()));
}
