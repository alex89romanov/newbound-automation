// This file is auto-generated and managed by the flowlang build script.
use flowlang::rustcmd::Transform;
pub mod test_vault;
pub mod used_by;
pub mod delete;
pub mod set;
pub mod list;
pub mod core;
pub fn cmdinit(cmds: &mut Vec<(String, Transform, String)>) {
    cmds.push(("zunpun1a1f02b1c0et2".to_string(), core::execute, "".to_string()));
    cmds.push(("pwhtvp1a1f02b554eg7".to_string(), list::execute, "".to_string()));
    cmds.push(("jpqzyh1a1f02b7e8epc".to_string(), set::execute, "".to_string()));
    cmds.push(("jhnhjq1a1f02ba74dq11".to_string(), delete::execute, "".to_string()));
    cmds.push(("yuxxsh1a1f02bd04ex16".to_string(), used_by::execute, "".to_string()));
    cmds.push(("wnglul1a1f02bf94eq1b".to_string(), test_vault::execute, "".to_string()));
}
