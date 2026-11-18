// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod http;
pub mod scripts;
pub mod automations;
pub mod engine;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    engine::cmdinit(cmds);
    automations::cmdinit(cmds);
    scripts::cmdinit(cmds);
    http::cmdinit(cmds);
}
