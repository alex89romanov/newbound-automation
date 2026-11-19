// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod test_scripts;
pub mod cancel;
pub mod shells;
pub mod run;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    cmds.push(("ttzuxq1a1f02aba8et5".to_string(), run::execute, "".to_string()));
    cmds.push(("knvpmv1a1f02c968dh11".to_string(), shells::execute, "".to_string()));
    cmds.push(("lwxukx1a1f02cbf8eg16".to_string(), cancel::execute, "".to_string()));
    cmds.push(("uugptw1a1f02ce890h1b".to_string(), test_scripts::execute, "".to_string()));
}
