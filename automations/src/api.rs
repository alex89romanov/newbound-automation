#![allow(non_camel_case_types, unused_variables, unused_imports, dead_code)]
pub use ::ndata::dataobject::DataObject;
pub use ::ndata::dataarray::DataArray;
pub use ::ndata::databytes::DataBytes;
pub use ::ndata::data::Data;

pub mod automations {
    pub mod automations {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn save(automation: Data, regenerate_token: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("automation", automation);
            d.set_property("regenerate_token", regenerate_token);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ggqsut1a1f009e651o34", d).get_object("a")
        }

        pub fn list() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tirzyi1a1f00bb214r3a", d).get_object("a")
        }

        pub fn get(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("yquxrx1a1f00bda4eq3f", d).get_object("a")
        }

        pub fn set_enabled(id: String, enabled: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.set_property("enabled", enabled);
            ::flowlang::rustcmd::RustCmd::call("wglljz1a1f00c020eu44", d).get_object("a")
        }

        pub fn duplicate(id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("oljmph1a1f00c294em49", d).get_object("a")
        }

        pub fn delete(id: String, delete_runs: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.set_property("delete_runs", delete_runs);
            ::flowlang::rustcmd::RustCmd::call("vwnlyy1a1f00c510fq4e", d).get_object("a")
        }

        pub fn catalog(nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("kuxvgw1a1f00c78ceg53", d).get_object("a")
        }

        pub fn run_now(id: String, data: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.set_property("data", data);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("igmwwh1a1f02d994eged", d).get_object("a")
        }

        pub fn webhook(id: Data, token: Data, nn_method: Data, nn_headers: Data, nn_params: Data, nn_body: Data, nn_querystring: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("id", id);
            d.set_property("token", token);
            d.set_property("nn_method", nn_method);
            d.set_property("nn_headers", nn_headers);
            d.set_property("nn_params", nn_params);
            d.set_property("nn_body", nn_body);
            d.set_property("nn_querystring", nn_querystring);
            ::flowlang::rustcmd::RustCmd::call("yozupg1a1f02dc40etf2", d).get_object("a")
        }

        pub fn test_records() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wglqhm1a1f03dcdcel4a", d).get_object("a")
        }

        pub fn mcp_oauth_callback(code: Data, state: Data, error: Data, iss: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("code", code);
            d.set_property("state", state);
            d.set_property("error", error);
            d.set_property("iss", iss);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("louvvk1a1f070480ez4", d).get_object("a")
        }

        pub fn preview_schedule(trigger: Data, updated: Data, count: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("trigger", trigger);
            d.set_property("updated", updated);
            d.set_property("count", count);
            ::flowlang::rustcmd::RustCmd::call("zknonw1a1f0afc79as5a", d).get_object("a")
        }

        pub fn descriptions() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rhgpsr1a1f0b3654ew66", d).get_object("a")
        }

        pub fn test_run(id: String, sample: Data, until: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.set_property("sample", sample);
            d.set_property("until", until);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("xltwjy1a1f0b3b00ek6b", d).get_object("a")
        }

        pub fn describe(automation: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("automation", automation);
            ::flowlang::rustcmd::RustCmd::call("xoohmy1a27944d3d6x1", d).get_object("a")
        }

        pub fn run(id: String, example: Data, until: Data, watching: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.set_property("example", example);
            d.set_property("until", until);
            d.set_property("watching", watching);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("mpgotj1a2b9dfd16dq2", d).get_object("a")
        }

    }
    pub mod engine {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn files() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uhmvpu1a1f0081d50p2e", d).get_object("a")
        }

        pub fn check(automation: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("automation", automation);
            ::flowlang::rustcmd::RustCmd::call("rusohn1a1f01bc00eq6c", d).get_object("a")
        }

        pub fn run(automation: String, trigger_kind: Data, trigger_data: Data, by: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("automation", &automation);
            d.set_property("trigger_kind", trigger_kind);
            d.set_property("trigger_data", trigger_data);
            d.set_property("by", by);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("vzjpov1a1f01fa18ew73", d).get_object("a")
        }

        pub fn cancel(run: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run", &run);
            ::flowlang::rustcmd::RustCmd::call("ilolqo1a1f01fdfcek78", d).get_object("a")
        }

        pub fn arm(automation: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("automation", &automation);
            ::flowlang::rustcmd::RustCmd::call("ltvnjw1a1f02c344egdc", d).get_object("a")
        }

        pub fn disarm(automation: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("automation", &automation);
            ::flowlang::rustcmd::RustCmd::call("vpqyhn1a1f02e0a0etf7", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hkstiv1a1f02e344enfc", d).get_object("a")
        }

        pub fn on_timer(automation: String, at: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("automation", &automation);
            d.put_int("at", at);
            ::flowlang::rustcmd::RustCmd::call("nmmoph1a1f02e5f4el101", d).get_object("a")
        }

        pub fn on_event(app: String, event: String, data: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("app", &app);
            d.put_string("event", &event);
            d.set_property("data", data);
            ::flowlang::rustcmd::RustCmd::call("jxiwxp1a1f02e898ez106", d).get_object("a")
        }

        pub fn event_slot_0() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xzwjwy1a1f02eb3cej10b", d).get_object("a")
        }

        pub fn event_slot_1() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yuuvwv1a1f02eddcey110", d).get_object("a")
        }

        pub fn event_slot_2() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lthxix1a1f02f080dk115", d).get_object("a")
        }

        pub fn event_slot_3() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xoznym1a1f02f328en11a", d).get_object("a")
        }

        pub fn event_slot_4() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zikqsl1a1f02f5c8ei11f", d).get_object("a")
        }

        pub fn event_slot_5() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("oyhzun1a1f02f86ces124", d).get_object("a")
        }

        pub fn event_slot_6() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qholxp1a1f02fb14ev129", d).get_object("a")
        }

        pub fn event_slot_7() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uvkotg1a1f02fdb8ek12e", d).get_object("a")
        }

        pub fn event_slot_8() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tspnzy1a1f03005ceo133", d).get_object("a")
        }

        pub fn event_slot_9() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sqmnyu1a1f030320ey138", d).get_object("a")
        }

        pub fn event_slot_10() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yvkypr1a1f0305ccew13d", d).get_object("a")
        }

        pub fn event_slot_11() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yyltmr1a1f030870el142", d).get_object("a")
        }

        pub fn event_slot_12() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yjnhgv1a1f030b14es147", d).get_object("a")
        }

        pub fn event_slot_13() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qwoljz1a1f030dbcel14c", d).get_object("a")
        }

        pub fn event_slot_14() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wmuorh1a1f031060es151", d).get_object("a")
        }

        pub fn event_slot_15() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yvxivh1a1f0312f8ek156", d).get_object("a")
        }

        pub fn test_templates() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pmjzxt1a1f03d4f4eg3b", d).get_object("a")
        }

        pub fn test_schedule() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lprqyj1a1f03d7a8em40", d).get_object("a")
        }

        pub fn test_run() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mzqmui1a1f03da44el45", d).get_object("a")
        }

    }
    pub mod runs {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list(automation: Data, status: Data, limit: Data, before: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("automation", automation);
            d.set_property("status", status);
            d.set_property("limit", limit);
            d.set_property("before", before);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("wyvzvn1a1f02008cep7d", d).get_object("a")
        }

        pub fn get(run: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run", &run);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("vxgjgk1a1f02031cen82", d).get_object("a")
        }

        pub fn log(run: String, step: String, offset: Data, limit: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run", &run);
            d.put_string("step", &step);
            d.set_property("offset", offset);
            d.set_property("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("xnuhwo1a1f0205aces87", d).get_object("a")
        }

        pub fn retry(run: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run", &run);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("roujni1a1f020844ek8c", d).get_object("a")
        }

        pub fn delete(run: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run", &run);
            ::flowlang::rustcmd::RustCmd::call("hvhzot1a1f020ad8em91", d).get_object("a")
        }

        pub fn prune(automation: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("automation", automation);
            ::flowlang::rustcmd::RustCmd::call("kthzpl1a1f020d6ceu96", d).get_object("a")
        }

        pub fn settings(keep_runs: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("keep_runs", keep_runs);
            ::flowlang::rustcmd::RustCmd::call("klylpo1a1f021004en9b", d).get_object("a")
        }

    }
    pub mod scripts {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn run(shell: String, script: Data, argv: Data, cwd: Data, env: Data, stdin: Data, timeout_secs: Data, run_id: Data, step_id: Data, automation_id: Data, redact: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("shell", &shell);
            d.set_property("script", script);
            d.set_property("argv", argv);
            d.set_property("cwd", cwd);
            d.set_property("env", env);
            d.set_property("stdin", stdin);
            d.set_property("timeout_secs", timeout_secs);
            d.set_property("run_id", run_id);
            d.set_property("step_id", step_id);
            d.set_property("automation_id", automation_id);
            d.set_property("redact", redact);
            ::flowlang::rustcmd::RustCmd::call("ttzuxq1a1f02aba8et5", d).get_object("a")
        }

        pub fn shells() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("knvpmv1a1f02c968dh11", d).get_object("a")
        }

        pub fn cancel(run_id: String, step_id: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run_id", &run_id);
            d.set_property("step_id", step_id);
            ::flowlang::rustcmd::RustCmd::call("lwxukx1a1f02cbf8eg16", d).get_object("a")
        }

        pub fn test_scripts() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uugptw1a1f02ce890h1b", d).get_object("a")
        }

    }
    pub mod http {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn request(method: String, url: String, headers: Data, query: Data, json: Data, body: Data, form: Data, timeout_secs: Data, follow_redirects: Data, expect: Data, redact: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("method", &method);
            d.put_string("url", &url);
            d.set_property("headers", headers);
            d.set_property("query", query);
            d.set_property("json", json);
            d.set_property("body", body);
            d.set_property("form", form);
            d.set_property("timeout_secs", timeout_secs);
            d.set_property("follow_redirects", follow_redirects);
            d.set_property("expect", expect);
            d.set_property("redact", redact);
            ::flowlang::rustcmd::RustCmd::call("oixvgk1a1f034460eo2b", d).get_object("a")
        }

        pub fn test_http() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mxnium1a1f0346b4ex30", d).get_object("a")
        }

    }
    pub mod vault {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn core() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zunpun1a1f02b1c0et2", d).get_object("a")
        }

        pub fn list() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pwhtvp1a1f02b554eg7", d).get_object("a")
        }

        pub fn set(name: String, kind: String, value: String, note: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("kind", &kind);
            d.put_string("value", &value);
            d.set_property("note", note);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("jpqzyh1a1f02b7e8epc", d).get_object("a")
        }

        pub fn delete(name: String, force: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.set_property("force", force);
            ::flowlang::rustcmd::RustCmd::call("jhnhjq1a1f02ba74dq11", d).get_object("a")
        }

        pub fn used_by(name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("yuxxsh1a1f02bd04ex16", d).get_object("a")
        }

        pub fn test_vault() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wnglul1a1f02bf94eq1b", d).get_object("a")
        }

    }
    pub mod mcp {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn client() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qohnvq1a1f0368dcew46", d).get_object("a")
        }

        pub fn servers() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pjkqul1a1f0384ecer4f", d).get_object("a")
        }

        pub fn add_server(server: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("server", server);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("mphhru1a1f038918eu54", d).get_object("a")
        }

        pub fn remove_server(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("qwwrlj1a1f038d48el59", d).get_object("a")
        }

        pub fn connect(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("yqupqn1a1f039178em5e", d).get_object("a")
        }

        pub fn tools(server: String, refresh: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("server", &server);
            d.set_property("refresh", refresh);
            ::flowlang::rustcmd::RustCmd::call("xtmxkn1a1f0393d8er63", d).get_object("a")
        }

        pub fn call(server: String, tool: String, args: Data, fingerprint: Data, timeout_secs: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("server", &server);
            d.put_string("tool", &tool);
            d.set_property("args", args);
            d.set_property("fingerprint", fingerprint);
            d.set_property("timeout_secs", timeout_secs);
            ::flowlang::rustcmd::RustCmd::call("mzmptv1a1f03963cem68", d).get_object("a")
        }

        pub fn test_mcp() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("gingjl1a1f0398a0eh6d", d).get_object("a")
        }

        pub fn oauth_start(server: String, origin: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("server", &server);
            d.set_property("origin", origin);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("sloqvp1a1f04f500enaa", d).get_object("a")
        }

    }
    pub mod test {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn echo(value: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("value", value);
            ::flowlang::rustcmd::RustCmd::call("mzipyw1a1f021258ena0", d).get_object("a")
        }

        pub fn fail(msg: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("msg", msg);
            ::flowlang::rustcmd::RustCmd::call("ngxkst1a1f0214a8eqa5", d).get_object("a")
        }

        pub fn sleep(ms: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("ms", ms);
            ::flowlang::rustcmd::RustCmd::call("giwnyl1a1f0216f8dzaa", d).get_object("a")
        }

        pub fn big(bytes: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("bytes", bytes);
            ::flowlang::rustcmd::RustCmd::call("myoylr1a1f021948eiaf", d).get_object("a")
        }

        pub fn flaky(key: Data, fail_times: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("key", key);
            d.set_property("fail_times", fail_times);
            ::flowlang::rustcmd::RustCmd::call("qivrik1a1f021b9cepb4", d).get_object("a")
        }

        pub fn ping(data: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("data", data);
            ::flowlang::rustcmd::RustCmd::call("uluxzi1a1f03159cei15b", d).get_object("a")
        }

    }
    pub mod actions {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn browse(path: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("path", path);
            ::flowlang::rustcmd::RustCmd::call("wkkkzx1a2794a26bcg15", d).get_object("a")
        }

        pub fn disks(warn_percent: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("warn_percent", warn_percent);
            ::flowlang::rustcmd::RustCmd::call("xgxlku1a2794a52f8x19", d).get_object("a")
        }

        pub fn check_site(url: String, timeout_secs: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            d.set_property("timeout_secs", timeout_secs);
            ::flowlang::rustcmd::RustCmd::call("hltshw1a2794a596fh1d", d).get_object("a")
        }

        pub fn peer_online(peer: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            ::flowlang::rustcmd::RustCmd::call("qwwtmm1a2794a5ea7j21", d).get_object("a")
        }

        pub fn zip(srcdir: String, destfile: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("srcdir", &srcdir);
            d.put_string("destfile", &destfile);
            ::flowlang::rustcmd::RustCmd::call("xnujqi1a2794a636fr25", d).get_object("a")
        }

        pub fn test_actions() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mmzpph1a2794b7daen2b", d).get_object("a")
        }

    }
}

