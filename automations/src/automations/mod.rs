// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod actions;
pub mod mcp;
pub mod vault;
pub mod http;
pub mod scripts;
pub mod test;
pub mod runs;
pub mod automations;
pub mod engine;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    engine::cmdinit(cmds);
    automations::cmdinit(cmds);
    runs::cmdinit(cmds);
    test::cmdinit(cmds);
    scripts::cmdinit(cmds);
    http::cmdinit(cmds);
    vault::cmdinit(cmds);
    mcp::cmdinit(cmds);
    actions::cmdinit(cmds);
}
