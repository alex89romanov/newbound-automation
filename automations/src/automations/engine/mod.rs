// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod cancel;
pub mod run;
pub mod check;
pub mod files;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    cmds.push(("uhmvpu1a1f0081d50p2e".to_string(), files::execute, "".to_string()));
    cmds.push(("rusohn1a1f01bc00eq6c".to_string(), check::execute, "".to_string()));
    cmds.push(("vzjpov1a1f01fa18ew73".to_string(), run::execute, "".to_string()));
    cmds.push(("ilolqo1a1f01fdfcek78".to_string(), cancel::execute, "".to_string()));
}
