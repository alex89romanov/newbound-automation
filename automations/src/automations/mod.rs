// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod vault;
pub mod automations;
pub mod engine;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    engine::cmdinit(cmds);
    automations::cmdinit(cmds);
    vault::cmdinit(cmds);
}
