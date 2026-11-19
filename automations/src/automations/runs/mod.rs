// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod settings;
pub mod prune;
pub mod delete;
pub mod retry;
pub mod log;
pub mod get;
pub mod list;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    cmds.push(("wyvzvn1a1f02008cep7d".to_string(), list::execute, "".to_string()));
    cmds.push(("vxgjgk1a1f02031cen82".to_string(), get::execute, "".to_string()));
    cmds.push(("xnuhwo1a1f0205aces87".to_string(), log::execute, "".to_string()));
    cmds.push(("roujni1a1f020844ek8c".to_string(), retry::execute, "".to_string()));
    cmds.push(("hvhzot1a1f020ad8em91".to_string(), delete::execute, "".to_string()));
    cmds.push(("kthzpl1a1f020d6ceu96".to_string(), prune::execute, "".to_string()));
    cmds.push(("klylpo1a1f021004en9b".to_string(), settings::execute, "".to_string()));
}
