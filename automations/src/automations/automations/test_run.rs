use ndata::dataobject::DataObject;
use ndata::data::Data;
use crate::automations::engine::files::*;
use crate::automations::automations::run::{object_param, start_button_run};

pub fn execute(o: DataObject) -> DataObject {
    ::flowlang::rustcmd::guard(&o, &["id", "sample", "until", "nn_sessionid"], || {
        let arg_0: String = o.get_string("id");
        let arg_1: Data = o.get_property("sample");
        let arg_2: Data = o.get_property("until");
        let arg_3: String = o.get_string("nn_sessionid");
        test_run(arg_0, arg_1, arg_2, arg_3)
    })
}

pub fn test_run(id: String, sample: Data, until: Data, nn_sessionid: String) -> DataObject {
// Old name of automations.run(id, sample, until, watching: true), kept for
// one version (AUT-1 D6). The run says example, not test.
let ex = match object_param(&sample, "The example") {
    Ok(x) => x,
    Err(e) => return reply_err(&e),
};
start_button_run(&id, ex, &until, true, false, &nn_sessionid)

}
