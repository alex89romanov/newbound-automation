use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::automations::run::{object_param, start_button_run};

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id", "data", "nn_sessionid"], || {
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("data");
        let arg_2: String = o.get_string("nn_sessionid");
        run_now(arg_0, arg_1, arg_2)
    })
}

pub fn run_now(id: String, data: Data, nn_sessionid: String) -> DataObject {
// Old name of automations.run, kept for one version (AUT-1 D6): a run with
// kind "manual" and data as trigger.data, whatever the automation's trigger.
let d = match object_param(&data, "data") {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
start_button_run(&id, d, &Data::DNull, false, true, &nn_sessionid)

}
