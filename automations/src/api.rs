#![allow(non_camel_case_types, unused_variables, unused_imports, dead_code)]
pub use ::ndata::dataobject::DataObject;
pub use ::ndata::dataarray::DataArray;
pub use ::ndata::databytes::DataBytes;
pub use ::ndata::data::Data;

pub mod agent {
    pub mod agent {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod llm {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn ask_llm(prompt: String, system_prompt: Data) -> String {
            let mut d = DataObject::new();
            d.put_string("prompt", &prompt);
            d.set_property("system_prompt", system_prompt);
            ::flowlang::rustcmd::RustCmd::call("rjuoqv19e8fc5c83ft4", d).get_string("a")
        }

        pub fn tool_loop(prompt: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("prompt", &prompt);
            ::flowlang::rustcmd::RustCmd::call("lnmvtl19edbeb72a7tc3a", d).get_object("a")
        }

        pub fn chat_llm(messages: DataArray, tools: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            ::flowlang::rustcmd::RustCmd::call("ytohmk19f70b2c09ck7ce2", d).get_object("a")
        }

        pub fn claude_code(messages: DataArray, tools: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            ::flowlang::rustcmd::RustCmd::call("mqghlt1a00a71c647q1", d).get_object("a")
        }

        pub fn llm_common() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yjtwjo1a0f76c075aw168", d).get_object("a")
        }

        pub fn llm_openai(messages: DataArray, tools: DataArray, model: String, temperature: f64, max_tokens: i64, arm: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            d.put_string("model", &model);
            d.put_float("temperature", temperature);
            d.put_int("max_tokens", max_tokens);
            d.put_string("arm", &arm);
            ::flowlang::rustcmd::RustCmd::call("kyrpov1a0f76c0e7cj16a", d).get_object("a")
        }

        pub fn llm_anthropic() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ltmonk1a0f76c15dag16c", d).get_object("a")
        }

        pub fn llm_gemini() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rosqph1a0f76c1d5fp16f", d).get_object("a")
        }

        pub fn llm_ollama(messages: DataArray, tools: DataArray, model: String, temperature: f64, max_tokens: i64, keep_alive: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            d.put_string("model", &model);
            d.put_float("temperature", temperature);
            d.put_int("max_tokens", max_tokens);
            d.put_string("keep_alive", &keep_alive);
            ::flowlang::rustcmd::RustCmd::call("gmjnvy1a0f76c2535s171", d).get_object("a")
        }

        pub fn llm_local(messages: DataArray, tools: DataArray, meta: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            d.put_object("meta", meta);
            ::flowlang::rustcmd::RustCmd::call("prnmjj1a0f76c2d46r173", d).get_object("a")
        }

        pub fn llm_remote(messages: DataArray, tools: DataArray, meta: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            d.put_object("meta", meta);
            ::flowlang::rustcmd::RustCmd::call("pktyxy1a0f76c2dddj175", d).get_object("a")
        }

        pub fn last_request() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hnnxvh1a0f8ea39d3g117", d).get_object("a")
        }

    }
    pub mod plugin {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn control_query(message: String, context: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("message", &message);
            d.put_object("context", context);
            ::flowlang::rustcmd::RustCmd::call("innxiu19ebbb8efe6yfdf", d).get_string("a")
        }

        pub fn list_tools() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sroyxx19ebde8708fk14aa", d).get_object("a")
        }

        pub fn describe_command(command_name: String, lang: String, returntype: String, groups: String, params: DataArray, imports: String, code: String, current_description: String) -> String {
            let mut d = DataObject::new();
            d.put_string("command_name", &command_name);
            d.put_string("lang", &lang);
            d.put_string("returntype", &returntype);
            d.put_string("groups", &groups);
            d.put_array("params", params);
            d.put_string("imports", &imports);
            d.put_string("code", &code);
            d.put_string("current_description", &current_description);
            ::flowlang::rustcmd::RustCmd::call("ktoprh19ec10b7907k1b87", d).get_string("a")
        }

    }
    pub mod agentloop {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn get_auto_approve() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ygtyyt1a0b6a79f48i2d7", d).get_object("a")
        }

        pub fn get_tool_budget() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vpiuwl1a0b6b267c5p2fd", d).get_object("a")
        }

    }
    pub mod agentprompt {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod memory {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod archivist {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn log_turn(venue: String, ask: String, reply: String, tools: String, author: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("venue", &venue);
            d.put_string("ask", &ask);
            d.put_string("reply", &reply);
            d.put_string("tools", &tools);
            d.put_string("author", &author);
            ::flowlang::rustcmd::RustCmd::call("zktsrl19fb904ad42r2", d).get_object("a")
        }

        pub fn consolidate() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lwzzvz19fb904b9f0m4", d).get_object("a")
        }

        pub fn queue_status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("grkhrm19fb91df28dj1", d).get_object("a")
        }

        pub fn remember(lib: String, domain: String, entry: DataObject, author: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("domain", &domain);
            d.put_object("entry", entry);
            d.put_string("author", &author);
            ::flowlang::rustcmd::RustCmd::call("kkjzwq19fec41bc01j1", d).get_object("a")
        }

        pub fn promote(lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("ovppsz1a001b4abacu1", d).get_object("a")
        }

        pub fn seed_export(domains: String, path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("domains", &domains);
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("wjrzko1a001b4c938j3", d).get_object("a")
        }

        pub fn bootstrap(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("qxinhl1a001b4d45ei5", d).get_object("a")
        }

        pub fn recall(query: String, domains: String, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("query", &query);
            d.put_string("domains", &domains);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("jwluwr1a0063833d7g1", d).get_object("a")
        }

        pub fn adjudicate(lib: String, domain: String, entry: DataObject, author: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("domain", &domain);
            d.put_object("entry", entry);
            d.put_string("author", &author);
            ::flowlang::rustcmd::RustCmd::call("ytjnql1a006791e27h1", d).get_object("a")
        }

        pub fn epistemic_work() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ixhqrg1a0068b1a0cx1", d).get_object("a")
        }

        pub fn decay(lib: String, domain: String, claim: String, author: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("domain", &domain);
            d.put_string("claim", &claim);
            d.put_string("author", &author);
            ::flowlang::rustcmd::RustCmd::call("mttpgg1a0068b31e0u3", d).get_object("a")
        }

        pub fn reverify(limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("xknmpg1a01a30b0bdw1", d).get_object("a")
        }

        pub fn connect(subject: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("subject", &subject);
            ::flowlang::rustcmd::RustCmd::call("slxnyn1a01a32718ar1", d).get_object("a")
        }

        pub fn wonder() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("thpngr1a01a328e34q1", d).get_object("a")
        }

        pub fn atlas_provide() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("unkxul1a2343c4cf7k1", d).get_object("a")
        }

    }
    pub mod chat {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn upload(filename: String, data_b64: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_string("data_b64", &data_b64);
            ::flowlang::rustcmd::RustCmd::call("sspmvm1a039233859t28", d).get_object("a")
        }

        pub fn session_index(op: String, id: String, arg: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("op", &op);
            d.put_string("id", &id);
            d.put_string("arg", &arg);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("kjntuo1a0f6c2de8br7e4", d).get_object("a")
        }

        pub fn session_open(id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("rznplq1a0f6c40cb5j7e9", d).get_object("a")
        }

        pub fn session_touch(id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("sgkymg1a0f6cc40cfx82b", d).get_object("a")
        }

        pub fn session_search(query: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("query", &query);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("zxsimq1a2179e500bq1", d).get_object("a")
        }

    }
    pub mod askrow {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod describebtn {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod prompts {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod executive {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn start() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qosmvt1a005283299g2", d).get_object("a")
        }

        pub fn stop() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ivhzuq1a005289448q4", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("posxgg1a005289fd4u6", d).get_object("a")
        }

        pub fn perceive(perception: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("perception", perception);
            ::flowlang::rustcmd::RustCmd::call("rstxhp1a00528ab29h8", d).get_object("a")
        }

        pub fn set_drive(acts_per_hour: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("acts_per_hour", acts_per_hour);
            ::flowlang::rustcmd::RustCmd::call("yhmiqo1a0068b5d24m5", d).get_object("a")
        }

        pub fn salience_log() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pqphsl1a0069ec4b0j1", d).get_object("a")
        }

        pub fn consolidate_room(min_quiet_s: i64, window: i64, budget: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("min_quiet_s", min_quiet_s);
            d.put_int("window", window);
            d.put_int("budget", budget);
            ::flowlang::rustcmd::RustCmd::call("qimijq1a01a19edbdl1", d).get_object("a")
        }

    }
    pub mod sensor {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn start() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("spjnyl1a00643ca37w2", d).get_object("a")
        }

        pub fn stop() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mlmloh1a00643d901g4", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("shvpqu1a00643e6b2p6", d).get_object("a")
        }

        pub fn system_sense() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("huqsxm1a01a171a3fv1", d).get_object("a")
        }

        pub fn git_sense() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tlurvg1a0245e69c0t1", d).get_object("a")
        }

    }
    pub mod model {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn salience(perception: DataObject, context: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("perception", perception);
            d.put_object("context", context);
            ::flowlang::rustcmd::RustCmd::call("gkrolu1a007e29aaeq2", d).get_object("a")
        }

        pub fn service_status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("smkzti1a007e309a2z4", d).get_object("a")
        }

        pub fn curriculum_export(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("uvwngs1a007e317dfx6", d).get_object("a")
        }

        pub fn bootstrap() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mmgqil1a007f2ef9dz1", d).get_object("a")
        }

        pub fn train_status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qmlyql1a00b6e9588w1", d).get_object("a")
        }

        pub fn get_settings() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pvstyk1a00b6edc7fo3", d).get_object("a")
        }

        pub fn set_setting(key: String, value: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("key", &key);
            d.put_string("value", &value);
            ::flowlang::rustcmd::RustCmd::call("snntws1a00b6eeefbp5", d).get_object("a")
        }

        pub fn promote_pointer() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rvkipx1a00b6f02c0y7", d).get_object("a")
        }

        pub fn metrics() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xwjiht1a00b8b4d59o1", d).get_object("a")
        }

        pub fn service_stop() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tqqiiv1a00f530e92n1", d).get_object("a")
        }

        pub fn user_promote() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pigtxk1a01099f7fby1", d).get_object("a")
        }

        pub fn user_rollback() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hjuwvn1a0109a1288u3", d).get_object("a")
        }

        pub fn persona_rederive() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wwhrxv1a01124a788x1", d).get_object("a")
        }

        pub fn persona_read() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uwlztr1a0113e5c0fn1", d).get_object("a")
        }

        pub fn persona_write(content: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("content", &content);
            ::flowlang::rustcmd::RustCmd::call("pyxiiz1a0113e7d1eu3", d).get_object("a")
        }

        pub fn import(name: String, source: String, backend: String, anchor: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("source", &source);
            d.put_string("backend", &backend);
            d.put_string("anchor", &anchor);
            ::flowlang::rustcmd::RustCmd::call("zszomo1a017741685j1", d).get_object("a")
        }

        pub fn models() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yjmwrj1a0177498a8v1", d).get_object("a")
        }

        pub fn model_remove(name: String, purge: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_boolean("purge", purge);
            ::flowlang::rustcmd::RustCmd::call("ggojst1a01774ad4dg1", d).get_object("a")
        }

        pub fn resources() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qzikks1a01776d049o1", d).get_object("a")
        }

        pub fn dataset_add(name: String, source: String, kind: String, format: String, holdout_every: i64, mode: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("source", &source);
            d.put_string("kind", &kind);
            d.put_string("format", &format);
            d.put_int("holdout_every", holdout_every);
            d.put_string("mode", &mode);
            ::flowlang::rustcmd::RustCmd::call("srzlok1a0178434d1k1", d).get_object("a")
        }

        pub fn dataset_list() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("iklvto1a017845e1ar1", d).get_object("a")
        }

        pub fn dataset_inspect(name: String, peek: i64, verify: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_int("peek", peek);
            d.put_boolean("verify", verify);
            ::flowlang::rustcmd::RustCmd::call("uvqhnt1a0178473cbm1", d).get_object("a")
        }

        pub fn dataset_snapshot(name: String, snapshot_name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("snapshot_name", &snapshot_name);
            ::flowlang::rustcmd::RustCmd::call("jimxoz1a0178489a2h1", d).get_object("a")
        }

        pub fn dataset_derive(name: String, out_name: String, transform: String, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("out_name", &out_name);
            d.put_string("transform", &transform);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("oopiwl1a01784a023z1", d).get_object("a")
        }

        pub fn dataset_remove(name: String, purge: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_boolean("purge", purge);
            ::flowlang::rustcmd::RustCmd::call("rvjoug1a01787534du1", d).get_object("a")
        }

        pub fn adapter_derive(name: String, dataset: String, base: String, targets: String, rank: i64, steps: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("dataset", &dataset);
            d.put_string("base", &base);
            d.put_string("targets", &targets);
            d.put_int("rank", rank);
            d.put_int("steps", steps);
            ::flowlang::rustcmd::RustCmd::call("uglrzs1a017b4932dm1", d).get_object("a")
        }

        pub fn adapter_apply(name: String, on: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_boolean("on", on);
            ::flowlang::rustcmd::RustCmd::call("rzrtvh1a017b4aa9ez1", d).get_object("a")
        }

        pub fn adapters() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zwhrqp1a017b4c175s1", d).get_object("a")
        }

        pub fn adapter_delete(name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("rpszoz1a017b4d8cez1", d).get_object("a")
        }

        pub fn recipe_author(name: String, base: String, mix: String, posture: String, steps: i64, lr: String, evals: String, notes: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("base", &base);
            d.put_string("mix", &mix);
            d.put_string("posture", &posture);
            d.put_int("steps", steps);
            d.put_string("lr", &lr);
            d.put_string("evals", &evals);
            d.put_string("notes", &notes);
            ::flowlang::rustcmd::RustCmd::call("goumpq1a01926744cg1", d).get_object("a")
        }

        pub fn recipe_clone(name: String, from: String, edits: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("from", &from);
            d.put_object("edits", edits);
            ::flowlang::rustcmd::RustCmd::call("jnhhkw1a01926c03eu1", d).get_object("a")
        }

        pub fn recipes() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nonruq1a01926d805k1", d).get_object("a")
        }

        pub fn recipe_remove(name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("wyhpqs1a01926eea0z1", d).get_object("a")
        }

        pub fn experiment(name: String, control: String, variant: String, budget_steps: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("control", &control);
            d.put_string("variant", &variant);
            d.put_int("budget_steps", budget_steps);
            ::flowlang::rustcmd::RustCmd::call("rzkmjv1a01927050dt1", d).get_object("a")
        }

        pub fn experiments() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jypzzo1a019271a79o1", d).get_object("a")
        }

        pub fn sft_run(name: String, dataset: String, base: String, rank: i64, steps: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("dataset", &dataset);
            d.put_string("base", &base);
            d.put_int("rank", rank);
            d.put_int("steps", steps);
            ::flowlang::rustcmd::RustCmd::call("uoioiv1a01938479ci1", d).get_object("a")
        }

        pub fn sft_promote(checkpoint: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("checkpoint", &checkpoint);
            ::flowlang::rustcmd::RustCmd::call("zzzosn1a019385f6fn1", d).get_object("a")
        }

        pub fn dataset_feed(name: String, kind: String, lines: String, lineage: String, provenance: String, holdout_every: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("kind", &kind);
            d.put_string("lines", &lines);
            d.put_string("lineage", &lineage);
            d.put_string("provenance", &provenance);
            d.put_int("holdout_every", holdout_every);
            ::flowlang::rustcmd::RustCmd::call("vvhumz1a019d18b18t1", d).get_object("a")
        }

        pub fn why_harvest(source: String, repo_path: String, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("source", &source);
            d.put_string("repo_path", &repo_path);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("gnvkzr1a01a0b0e05g1", d).get_object("a")
        }

        pub fn harvest_report(window_days: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("window_days", window_days);
            ::flowlang::rustcmd::RustCmd::call("hgkzok1a01a3db91ck1", d).get_object("a")
        }

        pub fn export_tick() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kwjqsj1a0f7e1d22cq394", d).get_object("a")
        }

    }
    pub mod msg {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn put(role: String, venue: String, content: String, entity: String, provenance: String, id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("role", &role);
            d.put_string("venue", &venue);
            d.put_string("content", &content);
            d.put_string("entity", &entity);
            d.put_string("provenance", &provenance);
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("mhtnxo1a019c47805n1", d).get_object("a")
        }

        pub fn get(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("qhtrpu1a019c59f5ep1", d).get_object("a")
        }

        pub fn recent(venue: String, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("venue", &venue);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("qvoxjm1a019c5b988h1", d).get_object("a")
        }

        pub fn expand_clipped(fragment: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("fragment", &fragment);
            ::flowlang::rustcmd::RustCmd::call("pzrpnp1a0b6e1cc06q9d", d).get_object("a")
        }

        pub fn capture(venue: String, messages: DataArray, entity: String, provenance: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("venue", &venue);
            d.put_array("messages", messages);
            d.put_string("entity", &entity);
            d.put_string("provenance", &provenance);
            ::flowlang::rustcmd::RustCmd::call("tvoqtn1a0f70d35bes95f", d).get_object("a")
        }

    }
    pub mod context {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn assemble(purpose: String, subject: String, budget: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("purpose", &purpose);
            d.put_string("subject", &subject);
            d.put_int("budget", budget);
            ::flowlang::rustcmd::RustCmd::call("qszxrr1a019d94db9r1", d).get_object("a")
        }

    }
    pub mod tools {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn ssh_run(host: String, cmd: String, timeout_secs: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("host", &host);
            d.put_string("cmd", &cmd);
            d.put_int("timeout_secs", timeout_secs);
            ::flowlang::rustcmd::RustCmd::call("lqmggg1a038e57681y2", d).get_object("a")
        }

        pub fn rsync_push(host: String, src: String, dst: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("host", &host);
            d.put_string("src", &src);
            d.put_string("dst", &dst);
            ::flowlang::rustcmd::RustCmd::call("mwqqpm1a038e5b92dn4", d).get_object("a")
        }

        pub fn get_time() -> i64 {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yjtzkw1a0ed711c7eq1", d).get_int("a")
        }

        pub fn read_file(path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("zimtvy1a0ed7164adw1", d).get_string("a")
        }

        pub fn list_dir(path: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("oxpnry1a0ed7192e6u1", d).get_array("a")
        }

        pub fn read_properties(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("ymgzvi1a0ed71c361w1", d).get_object("a")
        }

        pub fn write_properties(path: String, data: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("lwviqs1a0ed71cd59j1", d).get_string("a")
        }

        pub fn get_path_info(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("nqojhg1a0ed71d6e3r1", d).get_object("a")
        }

        pub fn run_local(argv: DataArray, timeout_secs: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("argv", argv);
            d.put_int("timeout_secs", timeout_secs);
            ::flowlang::rustcmd::RustCmd::call("nsuqxx1a0ed71e06bk1", d).get_object("a")
        }

    }
    pub mod plan {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn board() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hgqxqv1a03a50c89cw8", d).get_object("a")
        }

        pub fn move_item(claim: String, lifecycle: String, base: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim", &claim);
            d.put_string("lifecycle", &lifecycle);
            d.put_string("base", &base);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ijyjoz1a03a510268ta", d).get_object("a")
        }

        pub fn add_item(claim: String, detail: String, parent: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim", &claim);
            d.put_string("detail", &detail);
            d.put_string("parent", &parent);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("uyunpg1a03a5137c3yc", d).get_object("a")
        }

        pub fn step_item(claim: String, base: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim", &claim);
            d.put_string("base", &base);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("opjijl1a158e0142bq1bd6", d).get_object("a")
        }

        pub fn worker_start() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("houmzl1a164f67b76ncc0", d).get_object("a")
        }

        pub fn worker_status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lnvhiz1a164f6bd27wcc2", d).get_object("a")
        }

        pub fn board_hash() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ivuywy1a16526c37aoe1f", d).get_object("a")
        }

        pub fn add_note(claim: String, note: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim", &claim);
            d.put_string("note", &note);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("sgxusm1a1689003c3wf4", d).get_object("a")
        }

        pub fn test_parent_coordination_eligibility() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lijoqw1a16fde422eg104", d).get_object("a")
        }

        pub fn set_autonomy(enabled: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_boolean("enabled", enabled);
            ::flowlang::rustcmd::RustCmd::call("wulhwh1a1706f7abap180", d).get_object("a")
        }

        pub fn activity_status(after: i64, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("after", after);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("jtjtqi1a170a9c443ye3", d).get_object("a")
        }

        pub fn activity_emit(run_id: String, event: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run_id", &run_id);
            d.put_object("event", event);
            ::flowlang::rustcmd::RustCmd::call("hqiyvu1a170ab764eje8", d).get_object("a")
        }

        pub fn activity_history(run_id: String, after: i64, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run_id", &run_id);
            d.put_int("after", after);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("nziuhh1a170b568f7m103", d).get_object("a")
        }

        pub fn continuity_context(entry: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("entry", entry);
            ::flowlang::rustcmd::RustCmd::call("xmpmpm1a170c21e04s155", d).get_object("a")
        }

        pub fn checkpoint(input: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("input", input);
            ::flowlang::rustcmd::RustCmd::call("gzvvxz1a170edb05ck227", d).get_object("a")
        }

        pub fn checkpoint_read(checkpoint: DataObject, fallback_text: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("checkpoint", checkpoint);
            d.put_string("fallback_text", &fallback_text);
            ::flowlang::rustcmd::RustCmd::call("jtqzuq1a170f0650ag22f", d).get_object("a")
        }

        pub fn test_continuity_contract() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zjzrxh1a1710a67b0o2ca", d).get_object("a")
        }

        pub fn continuity_status(claim: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim", &claim);
            ::flowlang::rustcmd::RustCmd::call("mgnmgi1a1710d320ck2d8", d).get_object("a")
        }

        pub fn run_control(run_id: String, claim: String, action: String, note: String, base: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run_id", &run_id);
            d.put_string("claim", &claim);
            d.put_string("action", &action);
            d.put_string("note", &note);
            d.put_string("base", &base);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("syhhtm1a172795455j611", d).get_object("a")
        }

        pub fn run_state() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qyjgkh1a1727aa651z616", d).get_object("a")
        }

        pub fn test_run_control_contract() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wpiwht1a17287e0f5n647", d).get_object("a")
        }

        pub fn add_subtask(parent: String, claim: String, detail: String, lifecycle: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("parent", &parent);
            d.put_string("claim", &claim);
            d.put_string("detail", &detail);
            d.put_string("lifecycle", &lifecycle);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("qizorr1a1acc07097r3fb", d).get_object("a")
        }

        pub fn step_lock() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("trzxxv1a1ad30b084u58c", d).get_object("a")
        }

        pub fn store(op: String, lib: String, ns: String, dry_run: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("op", &op);
            d.put_string("lib", &lib);
            d.put_string("ns", &ns);
            d.put_boolean("dry_run", dry_run);
            ::flowlang::rustcmd::RustCmd::call("ivqkkl1a1c6960811q5", d).get_object("a")
        }

        pub fn test_store_contract() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jyvhjx1a1c696ef2an7", d).get_object("a")
        }

        pub fn compat() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yznqrh1a1c69f128ds1", d).get_object("a")
        }

        pub fn test_cutover_contract() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("otksyr1a1c6a2dc1aib", d).get_object("a")
        }

        pub fn remove_item(claim: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim", &claim);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("plztpw1a1c6a92b21hb", d).get_object("a")
        }

    }
    pub mod browser {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn eval(js: String, timeout_ms: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("js", &js);
            d.put_int("timeout_ms", timeout_ms);
            ::flowlang::rustcmd::RustCmd::call("xhuqpr1a03b7fe957i8", d).get_object("a")
        }

        pub fn open(url: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            ::flowlang::rustcmd::RustCmd::call("jqgspz1a03b805a1bja", d).get_object("a")
        }

        pub fn goto(url: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            ::flowlang::rustcmd::RustCmd::call("tzwzqk1a03b80b9a5zc", d).get_object("a")
        }

        pub fn text(selector: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("selector", &selector);
            ::flowlang::rustcmd::RustCmd::call("lxgqyp1a03b80e4c0te", d).get_object("a")
        }

        pub fn click(selector: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("selector", &selector);
            ::flowlang::rustcmd::RustCmd::call("igmtmw1a03b810adfk10", d).get_object("a")
        }

        pub fn fill(selector: String, value: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("selector", &selector);
            d.put_string("value", &value);
            ::flowlang::rustcmd::RustCmd::call("nhvyyr1a03b817969g14", d).get_object("a")
        }

        pub fn wait_for(selector: String, timeout_ms: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("selector", &selector);
            d.put_int("timeout_ms", timeout_ms);
            ::flowlang::rustcmd::RustCmd::call("xkiujg1a03b821c3fu16", d).get_object("a")
        }

        pub fn close() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ykmzmg1a03b82db11g1e", d).get_object("a")
        }

        pub fn screenshot(url: String, path: String, width: i64, height: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            d.put_string("path", &path);
            d.put_int("width", width);
            d.put_int("height", height);
            ::flowlang::rustcmd::RustCmd::call("rvuzgy1a03fb16529n1", d).get_object("a")
        }

        pub fn act(action: String, selector: String, arg: String, timeout_ms: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("action", &action);
            d.put_string("selector", &selector);
            d.put_string("arg", &arg);
            d.put_int("timeout_ms", timeout_ms);
            ::flowlang::rustcmd::RustCmd::call("mqgnnp1a10bcf38a1j18d", d).get_object("a")
        }

        pub fn find_text(query: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("query", &query);
            ::flowlang::rustcmd::RustCmd::call("pkupwt1a10c9da63bv3a", d).get_object("a")
        }

    }
    pub mod browser_builder {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn builder_status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("gvozsx1a03ddbd726n20", d).get_object("a")
        }

        pub fn set_config(key: String, value: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("key", &key);
            d.put_string("value", &value);
            ::flowlang::rustcmd::RustCmd::call("utnyms1a03ddc23f4y22", d).get_object("a")
        }

        pub fn materialize_kit() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wtuxuj1a03ddc855aq24", d).get_object("a")
        }

        pub fn apply_patch() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kzmmqr1a03ddce867n26", d).get_object("a")
        }

        pub fn run_stage(stage: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("stage", &stage);
            ::flowlang::rustcmd::RustCmd::call("qquzjv1a03ddd9cc1y28", d).get_object("a")
        }

        pub fn stage_log(tail_lines: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("tail_lines", tail_lines);
            ::flowlang::rustcmd::RustCmd::call("wkttsj1a03dddee5ek2a", d).get_object("a")
        }

        pub fn stop_build() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tggjti1a03dde0bb4i2c", d).get_object("a")
        }

        pub fn install(mode: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mode", &mode);
            ::flowlang::rustcmd::RustCmd::call("jnuoor1a03dde99c1l2e", d).get_object("a")
        }

        pub fn repatch() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uxxoxp1a073004790n1", d).get_object("a")
        }

    }
    pub mod committer {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn set_enabled(repo: String, enabled: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_boolean("enabled", enabled);
            ::flowlang::rustcmd::RustCmd::call("mvpptg1a1018f7572k1a79", d).get_object("a")
        }

        pub fn compose_message(repo: String, unit: String, siblings: String, changes: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("unit", &unit);
            d.put_string("siblings", &siblings);
            d.put_array("changes", changes);
            ::flowlang::rustcmd::RustCmd::call("stxkgw1a101903675m1a7c", d).get_object("a")
        }

        pub fn sweep() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qjqlvj1a101918b6fx1a81", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zwullg1a10191fcd8p1a84", d).get_object("a")
        }

        pub fn sweep_repo(repo: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            ::flowlang::rustcmd::RustCmd::call("jhktss1a1c65be826v3", d).get_object("a")
        }

    }
    pub mod stage {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod memorypane {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn claims(lib: String, ctl: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            ::flowlang::rustcmd::RustCmd::call("qxtkkr1a1e0aaadc6t5", d).get_object("a")
        }

    }
    pub mod connectors {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn tools() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("knxutv1a1f0d31e4eoa", d).get_object("a")
        }

        pub fn test_policy() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("goupos1a1f0d47c0fx10", d).get_object("a")
        }

        pub fn start(service: String, goal: String, docs_url: Data, base_url: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("service", &service);
            d.put_string("goal", &goal);
            d.set_property("docs_url", docs_url);
            d.set_property("base_url", base_url);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ihwwrl1a1f0d6d88es19", d).get_object("a")
        }

        pub fn note_typed(build: String, hashes: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("build", &build);
            d.set_property("hashes", hashes);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("zusxor1a1f0d7130ei1e", d).get_object("a")
        }

        pub fn confirm_plan(build: String, decision: String, plan: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("build", &build);
            d.put_string("decision", &decision);
            d.set_property("plan", plan);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("pwpgsh1a1f0d74d0ew23", d).get_object("a")
        }

        pub fn call(build: String, tool: String, args: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("build", &build);
            d.put_string("tool", &tool);
            d.set_property("args", args);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("yotglz1a1f0d9014el28", d).get_object("a")
        }

        pub fn list(nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("hojmwi1a1f10b440ey2", d).get_object("a")
        }

    }
}

pub mod app {
    pub mod api {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod app {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn apps() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ynjjnl182f0c30c2ej26bb", d).get_array("a")
        }

        pub fn asset(nn_path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_path", &nn_path);
            ::flowlang::rustcmd::RustCmd::call("hxusrn182ebab0fc8o1102", d).get_string("a")
        }

        pub fn assets(lib: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("uirppm183059f5a37z1b0c", d).get_array("a")
        }

        pub fn delete(lib: String, id: String, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("id", &id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("mhnrjq18347bcd5f7t27", d).get_string("a")
        }

        pub fn deletelib(lib: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("hkgorn1834268eb07k1406", d).get_string("a")
        }

        pub fn deviceid() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jypyqw1836795f8fbn2", d).get_string("a")
        }

        pub fn eventoff(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("xrysgt18350cb35cet3", d).get_string("a")
        }

        pub fn eventon(id: String, app: String, event: String, cmdlib: String, cmdid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("app", &app);
            d.put_string("event", &event);
            d.put_string("cmdlib", &cmdlib);
            d.put_string("cmdid", &cmdid);
            ::flowlang::rustcmd::RustCmd::call("wlnoru18350ecc36cr4", d).get_string("a")
        }

        pub fn events(app: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("app", &app);
            ::flowlang::rustcmd::RustCmd::call("spumvi1834c2cf1e6t2", d).get_array("a")
        }

        pub fn exec(lib: String, id: String, args: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("id", &id);
            d.put_object("args", args);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("thoxjp182ee8eaebdt225", d).get_object("a")
        }

        pub fn jsapi(nn_path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_path", &nn_path);
            ::flowlang::rustcmd::RustCmd::call("zmzwjn182ee9c7f0ar314", d).get_object("a")
        }

        pub fn libs() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vtnluk1834262fb3fl137e", d).get_array("a")
        }

        pub fn login(user: String, pass: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("user", &user);
            d.put_string("pass", &pass);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ztizvj182ee99186cp2d2", d).get_object("a")
        }

        pub fn newlib(lib: String, readers: DataArray, writers: DataArray) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_array("readers", readers);
            d.put_array("writers", writers);
            ::flowlang::rustcmd::RustCmd::call("stskpj183421d8115xd3f", d).get_string("a")
        }

        pub fn read(lib: String, id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("id", &id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("nyzimq182eabf7339p7c5", d).get_object("a")
        }

        pub fn settings(settings: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("settings", settings);
            ::flowlang::rustcmd::RustCmd::call("knhvsn182f9997b1dxd04", d).get_object("a")
        }

        pub fn spawn(lib: String, ctl: String, cmd: String, args: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            ::flowlang::rustcmd::RustCmd::call("tvigvw19268109f0fg2a60", d).get_object("a")
        }

        pub fn timeroff(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("hompli1835678a4efz2", d).get_string("a")
        }

        pub fn timeron(id: String, data: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("spjvvp183568021f1o2", d).get_string("a")
        }

        pub fn uninstall(app: String) -> String {
            let mut d = DataObject::new();
            d.put_string("app", &app);
            ::flowlang::rustcmd::RustCmd::call("gttrqg18303bc96c9w898", d).get_string("a")
        }

        pub fn unique_session_id() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ynpmir183479da2b9r25f8", d).get_string("a")
        }

        pub fn write(lib: String, id: Data, data: DataObject, readers: Data, writers: Data, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.set_property("id", id);
            d.put_object("data", data);
            d.set_property("readers", readers);
            d.set_property("writers", writers);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("yjjxqk18303e75f8atb5a", d).get_object("a")
        }

    }
    pub mod appcard {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod appinfo {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod dial {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod list {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod list_item {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod login {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod service {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn init() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mjkrmm183e1fdb2d2r8", d).get_string("a")
        }

        pub fn test_path_traversal() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ixvtqm1a1ee719698y4", d).get_object("a")
        }

    }
    pub mod shape {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod ui {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod ui_reference {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod util {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn hash(file: String) -> String {
            let mut d = DataObject::new();
            d.put_string("file", &file);
            ::flowlang::rustcmd::RustCmd::call("kgkxpw183664f5554q4", d).get_string("a")
        }

        pub fn init() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("thtpku18366290644p4", d).get_string("a")
        }

        pub fn zip(srcdir: String, destfile: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("srcdir", &srcdir);
            d.put_string("destfile", &destfile);
            ::flowlang::rustcmd::RustCmd::call("guuqrj1836147b650zd", d).get_boolean("a")
        }

    }
    pub mod sceneexpr {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod scenetokens {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod scenedoc {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod sceneproject {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod tokens {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod webgl {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod home {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod scenehost {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod alerts {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn kinds() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zjuuxj1a27a0b4e0en1", d).get_object("a")
        }

        pub fn set_kind(kind: String, on: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("kind", &kind);
            d.set_property("on", on);
            ::flowlang::rustcmd::RustCmd::call("xioljq1a27a0b79abv1", d).get_object("a")
        }

        pub fn notify(alert: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("alert", alert);
            ::flowlang::rustcmd::RustCmd::call("vrvnru1a27a0b8cc1y1", d).get_object("a")
        }

        pub fn on_notify(alert: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("alert", alert);
            ::flowlang::rustcmd::RustCmd::call("jpspsh1a27a0b9fc3x1", d).get_object("a")
        }

        pub fn since(seq: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seq", seq);
            ::flowlang::rustcmd::RustCmd::call("vxqhmm1a27a0bb302o1", d).get_object("a")
        }

        pub fn away(seq: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seq", seq);
            ::flowlang::rustcmd::RustCmd::call("mmsqru1a27a0bc660o1", d).get_object("a")
        }

        pub fn list() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("znuimi1a290ed7564j1", d).get_object("a")
        }

        pub fn read(seqs: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("seqs", seqs);
            ::flowlang::rustcmd::RustCmd::call("jsnkgx1a290ed8a6bn1", d).get_object("a")
        }

        pub fn remove(seqs: Data, app: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("seqs", seqs);
            d.set_property("app", app);
            ::flowlang::rustcmd::RustCmd::call("khphnx1a290ed9e86w1", d).get_object("a")
        }

    }
    pub mod https {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn listener() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("igsptr1a28012d633s1", d).get_object("a")
        }

        pub fn renew() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hmwstz1a280189cddp1", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xxwiqs1a2801b2c31q1", d).get_object("a")
        }

        pub fn enable() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("gkwiyv1a2801b402fn1", d).get_object("a")
        }

        pub fn disable() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xlwoss1a2801b554dj1", d).get_object("a")
        }

        pub fn check() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nzpwtn1a2801b693fg1", d).get_object("a")
        }

        pub fn secure_url(host: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("host", &host);
            ::flowlang::rustcmd::RustCmd::call("homhwj1a2801b7c99j1", d).get_object("a")
        }

    }
    pub mod header {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod atlas {
    pub mod atlas {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn index(lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("hlqomw1a234151865s9", d).get_object("a")
        }

        pub fn graph(focus: String, depth: i64, kinds: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("focus", &focus);
            d.put_int("depth", depth);
            d.put_string("kinds", &kinds);
            ::flowlang::rustcmd::RustCmd::call("okutts1a23416f341l10", d).get_object("a")
        }

        pub fn node(addr: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("addr", &addr);
            ::flowlang::rustcmd::RustCmd::call("iijthp1a234172f28o13", d).get_object("a")
        }

        pub fn runtime() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hphlrn1a234587a9ei4", d).get_object("a")
        }

        pub fn history(lib: String, since: i64, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_int("since", since);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("uhwlng1a2346778b7q1", d).get_object("a")
        }

        pub fn view(op: String, name: String, view: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("op", &op);
            d.put_string("name", &name);
            d.put_object("view", view);
            ::flowlang::rustcmd::RustCmd::call("pkwyzh1a23470c197p1", d).get_object("a")
        }

        pub fn peers() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hwurkj1a234796d06k1", d).get_object("a")
        }

        pub fn peer_graph(uuid: String, focus: String, depth: i64, kinds: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("focus", &focus);
            d.put_int("depth", depth);
            d.put_string("kinds", &kinds);
            ::flowlang::rustcmd::RustCmd::call("suiznp1a23479f007i4", d).get_object("a")
        }

    }
    pub mod field {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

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

        pub fn list(automation: Data, status: Data, limit: Data, before: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("automation", automation);
            d.set_property("status", status);
            d.set_property("limit", limit);
            d.set_property("before", before);
            ::flowlang::rustcmd::RustCmd::call("wyvzvn1a1f02008cep7d", d).get_object("a")
        }

        pub fn get(run: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("run", &run);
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

pub mod calls {
    pub mod calls {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn about() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("luhrtr1a230b81f57l5", d).get_object("a")
        }

        pub fn hello(nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("wurmpz1a230bb5617oa", d).get_string("a")
        }

        pub fn ring(id: String, kind: String, offer: String, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("kind", &kind);
            d.put_string("offer", &offer);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("gjumqj1a230bb7c17ke", d).get_string("a")
        }

        pub fn answered(id: String, answer: String, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("answer", &answer);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("gkriwt1a230bba217g12", d).get_string("a")
        }

        pub fn remote_hangup(id: String, reason: String, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("reason", &reason);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("txxntm1a230bbc817n16", d).get_string("a")
        }

        pub fn remote_signal(id: String, sigtype: String, sdp: String, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("sigtype", &sigtype);
            d.put_string("sdp", &sdp);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("noohkt1a230bbee17k1a", d).get_string("a")
        }

        pub fn peers() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ukkjju1a230bc1457g1e", d).get_object("a")
        }

        pub fn check(peer: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            ::flowlang::rustcmd::RustCmd::call("qnzwtz1a230bc3a97j22", d).get_object("a")
        }

        pub fn call(peer: String, kind: String, offer: String, tab: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("kind", &kind);
            d.put_string("offer", &offer);
            d.put_string("tab", &tab);
            ::flowlang::rustcmd::RustCmd::call("tzpzgh1a230bc60d7q26", d).get_object("a")
        }

        pub fn answer(id: String, sdp: String, tab: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("sdp", &sdp);
            d.put_string("tab", &tab);
            ::flowlang::rustcmd::RustCmd::call("nzgliu1a230bc8717l2a", d).get_object("a")
        }

        pub fn decline(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("zsxwtr1a230bcad57v2e", d).get_object("a")
        }

        pub fn hangup(id: String, reason: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("reason", &reason);
            ::flowlang::rustcmd::RustCmd::call("gzoxzn1a230bcd397p32", d).get_object("a")
        }

        pub fn signal(id: String, sigtype: String, sdp: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("sigtype", &sigtype);
            d.put_string("sdp", &sdp);
            ::flowlang::rustcmd::RustCmd::call("qyisox1a230bcf9d7k36", d).get_object("a")
        }

        pub fn state(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("xwplzy1a230bd2017v3a", d).get_object("a")
        }

        pub fn active() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zpzipu1a230bd4657l3e", d).get_object("a")
        }

        pub fn history(peer: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            ::flowlang::rustcmd::RustCmd::call("tkogxq1a230bd6c97s42", d).get_object("a")
        }

        pub fn save_chat(id: String, chat: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_array("chat", chat);
            ::flowlang::rustcmd::RustCmd::call("xztqph1a230bd9317n46", d).get_object("a")
        }

        pub fn settings() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rpwxqw1a230bdb997k4a", d).get_object("a")
        }

        pub fn set_setting(key: String, value: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("key", &key);
            d.set_property("value", value);
            ::flowlang::rustcmd::RustCmd::call("loutgw1a230bde017g4e", d).get_object("a")
        }

        pub fn set_allow(peer: String, allow: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_boolean("allow", allow);
            ::flowlang::rustcmd::RustCmd::call("illrsi1a230be0697u52", d).get_object("a")
        }

        pub fn clear_history() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("iikwos1a230be2d57u56", d).get_object("a")
        }

        pub fn init() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vhyzpt1a230be5417i5a", d).get_string("a")
        }

        pub fn media(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("iupxhw1a230f70597m35", d).get_object("a")
        }

        pub fn ring_group(id: String, kind: String, offer: String, room: DataObject, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("kind", &kind);
            d.put_string("offer", &offer);
            d.put_object("room", room);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("hmnwls1a280535458z6", d).get_string("a")
        }

        pub fn invite(room: String, peer: String, kind: String, offer: String, tab: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("room", &room);
            d.put_string("peer", &peer);
            d.put_string("kind", &kind);
            d.put_string("offer", &offer);
            d.put_string("tab", &tab);
            ::flowlang::rustcmd::RustCmd::call("wtutng1a28053ab66g9", d).get_object("a")
        }

        pub fn room(room: String, host: String, members: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("room", &room);
            d.put_string("host", &host);
            d.set_property("members", members);
            ::flowlang::rustcmd::RustCmd::call("nvnzgy1a28053b00cuc", d).get_object("a")
        }

        pub fn leave(room: String, reason: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("room", &room);
            d.put_string("reason", &reason);
            ::flowlang::rustcmd::RustCmd::call("nuvglr1a28053b4cbnf", d).get_object("a")
        }

        pub fn notes_always(peer: String, on: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_boolean("on", on);
            ::flowlang::rustcmd::RustCmd::call("ztjgnz1a284d05c48w2", d).get_object("a")
        }

        pub fn rec_start(id: String, mode: String, mime: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("mode", &mode);
            d.put_string("mime", &mime);
            ::flowlang::rustcmd::RustCmd::call("ozrmxt1a286895ed9x2", d).get_object("a")
        }

        pub fn rec_chunk(file: String, seq: i64, at: i64, data: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("file", &file);
            d.put_int("seq", seq);
            d.put_int("at", at);
            d.put_string("data", &data);
            ::flowlang::rustcmd::RustCmd::call("ixigjn1a286896570i6", d).get_object("a")
        }

        pub fn rec_stop(file: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("file", &file);
            ::flowlang::rustcmd::RustCmd::call("htyivl1a286896c24sa", d).get_object("a")
        }

        pub fn rec_get(file: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("file", &file);
            ::flowlang::rustcmd::RustCmd::call("tsqwrt1a2868972d7ve", d).get_object("a")
        }

        pub fn rec_delete(file: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("file", &file);
            ::flowlang::rustcmd::RustCmd::call("gqrqmj1a28689796ez12", d).get_object("a")
        }

        pub fn rec_always(peer: String, on: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_boolean("on", on);
            ::flowlang::rustcmd::RustCmd::call("viwvnt1a286898014l16", d).get_object("a")
        }

    }
    pub mod tile {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod ring {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod camera {
    pub mod camera {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn available() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vjpitv1843dfcd472td7", d).get_object("a")
        }

        pub fn events() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vyywsl18495656547m98", d).get_array("a")
        }

        pub fn init() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lpxgsi18439f44808s89", d).get_string("a")
        }

        pub fn keyframe(timestamp: String) -> String {
            let mut d = DataObject::new();
            d.put_string("timestamp", &timestamp);
            ::flowlang::rustcmd::RustCmd::call("uypumz184f29704cbs39", d).get_string("a")
        }

        pub fn keyframes(nn_path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_path", &nn_path);
            ::flowlang::rustcmd::RustCmd::call("zvlkyu184b51974e2qa", d).get_string("a")
        }

        pub fn last_keyframe() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kwpmxu1844e0f248am45", d).get_string("a")
        }

        pub fn on_capture(jpg: String, timestamp: i64, mp4: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jpg", &jpg);
            d.put_int("timestamp", timestamp);
            d.put_string("mp4", &mp4);
            ::flowlang::rustcmd::RustCmd::call("twnymk1844db44f3fve4", d).get_string("a")
        }

        pub fn play(nn_path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_path", &nn_path);
            ::flowlang::rustcmd::RustCmd::call("guwsgi184b8daca10re", d).get_string("a")
        }

        pub fn remove_old() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vgxvrr184f385730fy1da", d).get_string("a")
        }

        pub fn settings(settings: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("settings", settings);
            ::flowlang::rustcmd::RustCmd::call("mgyrou18447eaa6c2l78e", d).get_object("a")
        }

        pub fn snapshot(device: String, format: String, width: String, height: String, rot: String) -> String {
            let mut d = DataObject::new();
            d.put_string("device", &device);
            d.put_string("format", &format);
            d.put_string("width", &width);
            d.put_string("height", &height);
            d.put_string("rot", &rot);
            ::flowlang::rustcmd::RustCmd::call("suqirv184446104d3x55", d).get_string("a")
        }

        pub fn start_recording() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lspkqt18439ff8220ta5", d).get_string("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("norphu18452a74484p2ed", d).get_object("a")
        }

        pub fn stop_recording() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lkiphi1844d32b0f5z24", d).get_string("a")
        }

        pub fn live() -> DataBytes {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sgmxup1869485c680qaa", d).get_bytes("a")
        }

        pub fn events_page(since: String, limit: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("since", &since);
            d.put_string("limit", &limit);
            ::flowlang::rustcmd::RustCmd::call("xuxzml19ff1f4faeau1", d).get_array("a")
        }

    }
    pub mod camera_settings {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod dvr {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod live {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod dvr_settings {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod dev {
    pub mod dev {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn check(lib: String, ctl: String, cmd: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("gsxkwg184e3fc96f9s2e1", d).get_string("a")
        }

        pub fn compile(lib: String, ctl: String, cmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("gjssly1834862d5acg37d9", d).get_object("a")
        }

        pub fn compile_rust() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mhxogz1858786d9e1scf", d).get_string("a")
        }

        pub fn install_lib(uuid: String, lib: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("kqgjmx1840a9081cdh172", d).get_boolean("a")
        }

        pub fn lib_archive(lib: String, version: i64) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_int("version", version);
            ::flowlang::rustcmd::RustCmd::call("uykmrm183dbd15cdeu7b", d).get_string("a")
        }

        pub fn lib_info(lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("knwozu1840a764abcu135", d).get_object("a")
        }

        pub fn rebuild_lib(lib: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("yypums1847731c7fap5", d).get_string("a")
        }

        pub fn activate_lib(lib: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("lrgoyo19fe9049accu1", d).get_string("a")
        }

        pub fn crate_versions() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wysojo1a052c43c59ha", d).get_object("a")
        }

        pub fn update_crates(flowlang: String, ndata: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("flowlang", &flowlang);
            d.put_string("ndata", &ndata);
            ::flowlang::rustcmd::RustCmd::call("mzhpqp1a052c4c270sc", d).get_object("a")
        }

        pub fn update_crates_status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nxnqxj1a052c503b6ke", d).get_object("a")
        }

        pub fn restart_instance() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zosxwm1a052c55690j10", d).get_string("a")
        }

        pub fn hard_reset(url: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            ::flowlang::rustcmd::RustCmd::call("lwnwig1a052f17ecdt4", d).get_object("a")
        }

        pub fn materialize_apps(lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("xoxqhg1a1d58553dcz1", d).get_object("a")
        }

        pub fn refresh_apps(lib: String, apps: DataArray, removed: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_array("apps", apps);
            d.put_array("removed", removed);
            ::flowlang::rustcmd::RustCmd::call("ztrojz1a1fa186c0ex1", d).get_object("a")
        }

        pub fn fetch_lib(uuid: String, lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("upgtwj1a24327c7c7n1", d).get_object("a")
        }

        pub fn activate_libs(libs: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("libs", libs);
            ::flowlang::rustcmd::RustCmd::call("ovuvtu1a24328d6c0w5", d).get_object("a")
        }

    }
    pub mod editcommand {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn compile_command(lib: String, control_name: String, cmd_name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("control_name", &control_name);
            d.put_string("cmd_name", &cmd_name);
            ::flowlang::rustcmd::RustCmd::call("wmjmsm19e30a16655r3439", d).get_object("a")
        }

        pub fn delete_command(lib: String, control_id: String, cmd_id: String, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("control_id", &control_id);
            d.put_string("cmd_id", &cmd_id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("zjkntl19e309a2635o3426", d).get_string("a")
        }

        pub fn save_command(lib: String, cmd_id: String, lang: String, code: String, imports: String, returntype: String, params: DataArray, desc: String, groups: String, readers: DataArray, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("cmd_id", &cmd_id);
            d.put_string("lang", &lang);
            d.put_string("code", &code);
            d.put_string("imports", &imports);
            d.put_string("returntype", &returntype);
            d.put_array("params", params);
            d.put_string("desc", &desc);
            d.put_string("groups", &groups);
            d.put_array("readers", readers);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("yqvnwh19e30916b04l3410", d).get_string("a")
        }

        pub fn read_command(lib: String, ctl: String, cmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("hkhmnw19e55777c46x41", d).get_object("a")
        }

        pub fn lookup_cmd_id(lib: String, ctl: String, cmd: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("vpqniv19e558047aeo59", d).get_string("a")
        }

    }
    pub mod editcontrol {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn add_component(lib: String, control_id: String, component_type: String, name: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("control_id", &control_id);
            d.put_string("component_type", &component_type);
            d.put_string("name", &name);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ywmyvk19e2d0d215ai2c5b", d).get_object("a")
        }

        pub fn appdata(data: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("vsxqui18332a86185i159", d).get_object("a")
        }

        pub fn get_control(lib: String, id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("ljxttx19e2c502d8bg2ab1", d).get_object("a")
        }

        pub fn get_publish_context(lib: String, control_id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("control_id", &control_id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("lhknos19e2d258cb6w2c94", d).get_object("a")
        }

        pub fn lookup_id(lib: String, name: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("ggkslj19e2c58bb61q2ac8", d).get_string("a")
        }

        pub fn publishapp(data: DataObject) -> DataArray {
            let mut d = DataObject::new();
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("iwvgmq1835bb194ffo8", d).get_array("a")
        }

        pub fn save_control(lib: String, id: String, html: String, css: String, js: String, groups: String, desc: String, readers: DataArray, inline_data: DataObject, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("id", &id);
            d.put_string("html", &html);
            d.put_string("css", &css);
            d.put_string("js", &js);
            d.put_string("groups", &groups);
            d.put_string("desc", &desc);
            d.put_array("readers", readers);
            d.put_object("inline_data", inline_data);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("uwoygr19e2c6bab55r2af6", d).get_string("a")
        }

    }
    pub mod github {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn import(url: String) -> String {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            ::flowlang::rustcmd::RustCmd::call("nnjgwh189dcdca95fq7c", d).get_string("a")
        }

        pub fn list() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lovuhn189dc981ebch2f", d).get_object("a")
        }

        pub fn update(lib: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("hioqsq19fe7789bcaj1", d).get_string("a")
        }

        pub fn remove(lib: String, delete_repository: bool) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_boolean("delete_repository", delete_repository);
            ::flowlang::rustcmd::RustCmd::call("lumrkn19fe778ea1bu3", d).get_string("a")
        }

    }
    pub mod libsettings {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn get_library_config(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("gxysqz19721b331c9r54", d).get_object("a")
        }

        pub fn save_library_config(data: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("wjhsqs19720f20d2ct8d", d).get_object("a")
        }

        pub fn scan_uses(lib: String, skip: String, write: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("skip", &skip);
            d.put_boolean("write", write);
            ::flowlang::rustcmd::RustCmd::call("gwkguy1a28ac11685q3", d).get_object("a")
        }

    }
    pub mod plugins {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_plugins() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zvmhyt19763d3e070i43", d).get_object("a")
        }

        pub fn available() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qhqrkh1a1e0c79732x1", d).get_object("a")
        }

    }
    pub mod workbench {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod sceneeditor {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod floweditor {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod floweditor3d {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod editor {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod preview {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod shelf {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod card {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod jump {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod frame {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod toast {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod session {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowdoc {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowproject {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowprims {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowlayout {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod facets {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod code {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_commands(lib: String, ctl: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            ::flowlang::rustcmd::RustCmd::call("ypmryt19ec1558019m1c2c", d).get_array("a")
        }

        pub fn list_controls(lib: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("nhpgow19e9ddf15a2k6", d).get_array("a")
        }

        pub fn list_libraries() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mtjtsw19e9dd5bcefg1de5", d).get_array("a")
        }

        pub fn add_library(lib: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("kqzknr19ec8a3ea32offa", d).get_string("a")
        }

        pub fn upsert_command(lib: String, ctl: String, cmd: String, lang: String, return_type: String, params: DataArray, imports: String, code_body: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("lang", &lang);
            d.put_string("return_type", &return_type);
            d.put_array("params", params);
            d.put_string("imports", &imports);
            d.put_string("code_body", &code_body);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ovwolr19ec8c38800z1047", d).get_object("a")
        }

        pub fn patch_command_body(lib: String, ctl: String, cmd: String, old_snippet: String, new_snippet: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("old_snippet", &old_snippet);
            d.put_string("new_snippet", &new_snippet);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("slvzur19ed5ad5cc7k2c99", d).get_object("a")
        }

        pub fn read_command(lib: String, ctl: String, cmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("krpzxz19ed5b4aed9v2cad", d).get_object("a")
        }

        pub fn delete_command(lib: String, ctl: String, cmd: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("xqjpyg19ed5c0337dy2cca", d).get_object("a")
        }

        pub fn search_commands(lib: String, ctl: String, query: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("query", &query);
            ::flowlang::rustcmd::RustCmd::call("shlglp19ed5d11bf9i2cf3", d).get_array("a")
        }

        pub fn invoke_command(lib: String, ctl: String, cmd: String, args: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            ::flowlang::rustcmd::RustCmd::call("hviwtu19ed5dc7dc5x2d10", d).get_object("a")
        }

        pub fn evaluate_rust(imports: String, code: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("imports", &imports);
            d.put_string("code", &code);
            ::flowlang::rustcmd::RustCmd::call("nwnguj19ee5977c28s1527", d).get_object("a")
        }

        pub fn read_control_facet(lib: String, ctl: String, facet: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("facet", &facet);
            ::flowlang::rustcmd::RustCmd::call("vwswvs19f95a61d29j3943", d).get_object("a")
        }

        pub fn patch_control_facet(lib: String, ctl: String, facet: String, old_snippet: String, new_snippet: String, base: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("facet", &facet);
            d.put_string("old_snippet", &old_snippet);
            d.put_string("new_snippet", &new_snippet);
            d.put_string("base", &base);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("uyonls19f95a61d2cp3945", d).get_object("a")
        }

        pub fn list_control_patches(lib: String, ctl: String, limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("zkjqpy19f95a61d2eu3947", d).get_object("a")
        }

        pub fn set_library_meta(lib: String, desc: String, groups: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("desc", &desc);
            d.put_string("groups", &groups);
            ::flowlang::rustcmd::RustCmd::call("ouqqjw19f95a61d2fu3949", d).get_object("a")
        }

        pub fn set_control_meta(lib: String, ctl: String, desc: String, groups: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("desc", &desc);
            d.put_string("groups", &groups);
            ::flowlang::rustcmd::RustCmd::call("trogig19f95a61d30w394b", d).get_object("a")
        }

        pub fn set_command_meta(lib: String, ctl: String, cmd: String, desc: String, groups: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("desc", &desc);
            d.put_string("groups", &groups);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("hlsjpo19f95a61d32q394d", d).get_object("a")
        }

        pub fn list_assets(lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("iltsxi19f96bdd724l566d", d).get_object("a")
        }

        pub fn write_asset(lib: String, name: String, content: String, tempfile: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("name", &name);
            d.put_string("content", &content);
            d.put_string("tempfile", &tempfile);
            ::flowlang::rustcmd::RustCmd::call("vxxmwl19f96bdd725r566f", d).get_object("a")
        }

        pub fn rename_asset(lib: String, from: String, to: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("from", &from);
            d.put_string("to", &to);
            ::flowlang::rustcmd::RustCmd::call("qosxxk19f96bdd725z5671", d).get_object("a")
        }

        pub fn delete_asset(lib: String, name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("qvipjk19f96bdd726s5673", d).get_object("a")
        }

        pub fn read_flow_body(lib: String, ctl: String, cmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("nprqom19f9925517fn789d", d).get_object("a")
        }

        pub fn write_flow_body(lib: String, ctl: String, cmd: String, body: DataObject, base: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("body", body);
            d.put_string("base", &base);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("vksvyz19f99255185j789f", d).get_object("a")
        }

        pub fn set_timer(lib: String, ctl: String, name: String, cmd: String, start: i64, startunit: String, interval: i64, intervalunit: String, repeat: bool, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("name", &name);
            d.put_string("cmd", &cmd);
            d.put_int("start", start);
            d.put_string("startunit", &startunit);
            d.put_int("interval", interval);
            d.put_string("intervalunit", &intervalunit);
            d.put_boolean("repeat", repeat);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("kxtnil19f99e8b05bj9cfd", d).get_object("a")
        }

        pub fn remove_timer(lib: String, ctl: String, name: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("name", &name);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ppjvhg19f99e8b05fv9cff", d).get_object("a")
        }

        pub fn set_event_handler(lib: String, ctl: String, name: String, bot: String, event: String, cmd: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("name", &name);
            d.put_string("bot", &bot);
            d.put_string("event", &event);
            d.put_string("cmd", &cmd);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("slwolg19f99e8b060l9d01", d).get_object("a")
        }

        pub fn remove_event_handler(lib: String, ctl: String, name: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("name", &name);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("lyqmyx19f99e8b061q9d03", d).get_object("a")
        }

        pub fn read_control_scene(lib: String, ctl: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            ::flowlang::rustcmd::RustCmd::call("vtynpg19fa345cd8eyb2ff", d).get_object("a")
        }

        pub fn write_control_scene(lib: String, ctl: String, scene: DataObject, base: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_object("scene", scene);
            d.put_string("base", &base);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ltwuws19fa345cd8erb301", d).get_object("a")
        }

        pub fn delete_library(lib: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("juhgqn19faf571a9az1", d).get_object("a")
        }

        pub fn delete_control(lib: String, ctl: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("tjhhxj19faf577471h1", d).get_object("a")
        }

        pub fn move_control(lib: String, ctl: String, to_lib: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("to_lib", &to_lib);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("pyjtgq19fb05aeb0cm1", d).get_object("a")
        }

        pub fn set_meta_identity(displayname: String, organization: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("displayname", &displayname);
            d.put_string("organization", &organization);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("pxilgw19fb08d4430k1", d).get_object("a")
        }

        pub fn get_meta_identity() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lgiozw19fb094fdfau1", d).get_object("a")
        }

        pub fn unpublish_app(lib: String, app: String, remove_runtime: bool, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("app", &app);
            d.put_boolean("remove_runtime", remove_runtime);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ijyuys19fb09ff451g1", d).get_object("a")
        }

        pub fn set_plugin(name: String, target_lib: String, target_ctl: String, plugin_lib: String, plugin_ctl: String, selector: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("target_lib", &target_lib);
            d.put_string("target_ctl", &target_ctl);
            d.put_string("plugin_lib", &plugin_lib);
            d.put_string("plugin_ctl", &plugin_ctl);
            d.put_string("selector", &selector);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("owxtlg19fb3b6cfd6v1", d).get_object("a")
        }

        pub fn remove_plugin(name: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("znpnwu19fb3b71711u3", d).get_object("a")
        }

        pub fn set_tags(lib: String, ctl: String, cmd: String, tags: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("tags", &tags);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("vsxqpy19fb84a1ba4m1", d).get_object("a")
        }

        pub fn set_groups(lib: String, ctl: String, cmd: String, groups: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("groups", &groups);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ywwgiq19fb84a4e57h3", d).get_object("a")
        }

        pub fn set_command_imports(lib: String, ctl: String, cmd: String, imports: String, label: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("imports", &imports);
            d.put_string("label", &label);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("opoush19fbdfbfefbn1", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ioyipx19feee23f1bq1", d).get_object("a")
        }

        pub fn create_control(lib: String, name: String, desc: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("name", &name);
            d.put_string("desc", &desc);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("isnhix1a108282fe6n3c", d).get_object("a")
        }

        pub fn find(kind: String, lib: String, ctl: String, cmd: String, name: String, id: String, source_kind: String, query: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("kind", &kind);
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("name", &name);
            d.put_string("id", &id);
            d.put_string("source_kind", &source_kind);
            d.put_string("query", &query);
            ::flowlang::rustcmd::RustCmd::call("zhwgvy1a10c906584k214", d).get_object("a")
        }

        pub fn trace_flow(lib: String, ctl: String, cmd: String, args: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("msuuqu1a165e00598r1161", d).get_object("a")
        }

        pub fn check_python(lib: String, ctl: String, cmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("tgzgxv1a19e04dfe3g1", d).get_object("a")
        }

        pub fn check_js(lib: String, ctl: String, cmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("uuowqh1a1a0efa6baj1", d).get_object("a")
        }

        pub fn patch_journal(op: String, lib: String, ctl: String, to_lib: String, entry: DataObject, limit: i64, dry_run: bool, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("op", &op);
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("to_lib", &to_lib);
            d.put_object("entry", entry);
            d.put_int("limit", limit);
            d.put_boolean("dry_run", dry_run);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("klvnjy1a1c17d9880h47", d).get_object("a")
        }

        pub fn convert_patch_journals(lib: String, ctl: String, limit: i64, dry_run: bool, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_int("limit", limit);
            d.put_boolean("dry_run", dry_run);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("wtturu1a1c1872c7av89", d).get_object("a")
        }

    }
    pub mod viewctx {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod git {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn gitrun(repo: String, verb: String, args: DataArray, mode: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("verb", &verb);
            d.put_array("args", args);
            d.put_string("mode", &mode);
            ::flowlang::rustcmd::RustCmd::call("nqypsj1a02428c568n8", d).get_object("a")
        }

        pub fn read(repo: String, verb: String, args: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("verb", &verb);
            d.put_array("args", args);
            ::flowlang::rustcmd::RustCmd::call("gnwoym1a02428f099ra", d).get_object("a")
        }

        pub fn write(repo: String, verb: String, args: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("verb", &verb);
            d.put_array("args", args);
            ::flowlang::rustcmd::RustCmd::call("qxjlkg1a024290af0wc", d).get_object("a")
        }

        pub fn remote_op(repo: String, verb: String, args: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("verb", &verb);
            d.put_array("args", args);
            ::flowlang::rustcmd::RustCmd::call("kjjhrz1a0242924e2ke", d).get_object("a")
        }

        pub fn set_repo(name: String, path: String, origin: String, role: String, autocommit: bool, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("path", &path);
            d.put_string("origin", &origin);
            d.put_string("role", &role);
            d.put_boolean("autocommit", autocommit);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ztnxkn1a0242976cdh10", d).get_object("a")
        }

        pub fn remove_repo(name: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ohzpil1a02429afb3x12", d).get_object("a")
        }

        pub fn repos() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qnmlxy1a02429d988k14", d).get_object("a")
        }

        pub fn autocommit_sweep() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xlqhrg1a02521633dv7", d).get_object("a")
        }

        pub fn merge_to_master(repo: String, branch: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("branch", &branch);
            ::flowlang::rustcmd::RustCmd::call("rwuprt1a05cfd1d26o118", d).get_object("a")
        }

        pub fn abandon_branch(repo: String, branch: String, discard: bool, delete_remote: bool, next_branch: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("branch", &branch);
            d.put_boolean("discard", discard);
            d.put_boolean("delete_remote", delete_remote);
            d.put_string("next_branch", &next_branch);
            ::flowlang::rustcmd::RustCmd::call("hgoiwu1a05cfe25f6g11c", d).get_object("a")
        }

        pub fn set_autocommit(name: String, autocommit: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_boolean("autocommit", autocommit);
            ::flowlang::rustcmd::RustCmd::call("hzykqu1a05d00c1a3r124", d).get_object("a")
        }

        pub fn store_status(repo: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            ::flowlang::rustcmd::RustCmd::call("olzqvh1a05d34239fp1", d).get_object("a")
        }

        pub fn commit_unit(repo: String, lib: String, ctl: String, message: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("message", &message);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("rgkipv1a05d34ad79m3", d).get_object("a")
        }

        pub fn repo_state(repo: String, fetch: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_boolean("fetch", fetch);
            ::flowlang::rustcmd::RustCmd::call("uptjzh1a0733cce74r7", d).get_object("a")
        }

        pub fn start_branch(repo: String, branch: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("branch", &branch);
            ::flowlang::rustcmd::RustCmd::call("ymlwwx1a0733d3513t9", d).get_object("a")
        }

        pub fn update_from_master(repo: String, branch: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("branch", &branch);
            ::flowlang::rustcmd::RustCmd::call("wrwzmq1a0733d8548hb", d).get_object("a")
        }

        pub fn carry_branch(repo: String, branch: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("branch", &branch);
            ::flowlang::rustcmd::RustCmd::call("ljkngp1a0740a1c47j1", d).get_object("a")
        }

        pub fn untrack_generated(repo: String, message: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("message", &message);
            ::flowlang::rustcmd::RustCmd::call("slhoyo1a0740a96d8s3", d).get_object("a")
        }

        pub fn commit_paths(repo: String, paths: DataArray, message: String, author: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_array("paths", paths);
            d.put_string("message", &message);
            d.put_string("author", &author);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("syixmu1a1c65a566fh1", d).get_object("a")
        }

        pub fn after_update(repo: String, old_head: String, new_head: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("repo", &repo);
            d.put_string("old_head", &old_head);
            d.put_string("new_head", &new_head);
            ::flowlang::rustcmd::RustCmd::call("gjymhm1a1fa195533h4", d).get_object("a")
        }

        pub fn overlay(op: String, repo: String, lib: String, entry: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("op", &op);
            d.put_string("repo", &repo);
            d.put_string("lib", &lib);
            d.put_object("entry", entry);
            ::flowlang::rustcmd::RustCmd::call("ktslky1a1fba9bd72u1", d).get_object("a")
        }

        pub fn local_only(op: String, repo: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("op", &op);
            d.put_string("repo", &repo);
            ::flowlang::rustcmd::RustCmd::call("hjzvoy1a27fa6fe35z1", d).get_object("a")
        }

    }
    pub mod flownode {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowspike {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowview3d {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowedit3d {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowtoken {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn step(state: DataObject, pick: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("state", state);
            d.put_object("pick", pick);
            ::flowlang::rustcmd::RustCmd::call("kwjhgp1a16a026788s1c8", d).get_object("a")
        }

        pub fn run(body: DataObject, args: DataObject, policy: String, budget: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("body", body);
            d.put_object("args", args);
            d.put_string("policy", &policy);
            d.put_int("budget", budget);
            ::flowlang::rustcmd::RustCmd::call("qktspz1a16a0b52e9u214", d).get_object("a")
        }

        pub fn validate(body: DataObject, args: DataObject, events: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("body", body);
            d.put_object("args", args);
            d.put_array("events", events);
            ::flowlang::rustcmd::RustCmd::call("phmyms1a16a0b6cbfw216", d).get_object("a")
        }

        pub fn parity(lib: String, ctl: String, cmd: String, args: DataObject, presets: DataObject, policy: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            d.put_object("presets", presets);
            d.put_string("policy", &policy);
            ::flowlang::rustcmd::RustCmd::call("uzuhpw1a16a0b877fz218", d).get_object("a")
        }

        pub fn drive(state: DataObject, mode: String, pick: DataObject, target: DataObject, budget: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("state", state);
            d.put_string("mode", &mode);
            d.put_object("pick", pick);
            d.put_object("target", target);
            d.put_int("budget", budget);
            ::flowlang::rustcmd::RustCmd::call("iijpnu1a16a2cc451mc1", d).get_object("a")
        }

        pub fn debug_reap() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xuyiro1a16a466259h99", d).get_object("a")
        }

        pub fn debug_stop(session: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            ::flowlang::rustcmd::RustCmd::call("lojxro1a16a467d30i9b", d).get_object("a")
        }

        pub fn debug_set_breakpoints(session: String, list: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            d.put_array("list", list);
            ::flowlang::rustcmd::RustCmd::call("lyxgmp1a16a4698d4x9d", d).get_object("a")
        }

        pub fn debug_step(session: String, mode: String, pick: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            d.put_string("mode", &mode);
            d.put_object("pick", pick);
            ::flowlang::rustcmd::RustCmd::call("wojtzq1a16a46b4bcy9f", d).get_object("a")
        }

        pub fn debug_state(session: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            ::flowlang::rustcmd::RustCmd::call("tgoxzr1a16a46d1d9ja2", d).get_object("a")
        }

        pub fn debug_start(lib: String, ctl: String, cmd: String, body: DataObject, args: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("body", body);
            d.put_object("args", args);
            ::flowlang::rustcmd::RustCmd::call("nmmhrq1a16a46ef33ra4", d).get_object("a")
        }

        pub fn run_flow(lib: String, ctl: String, cmd: String, args: DataObject, events: i64, budget: i64, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            d.put_int("events", events);
            d.put_int("budget", budget);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("zixhvt1a1921dffe4of5", d).get_object("a")
        }

    }
    pub mod flowdebug {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod search {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn index(lib: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            ::flowlang::rustcmd::RustCmd::call("liktqq1a1d0627555v2", d).get_object("a")
        }

        pub fn query(lib: String, ctl: String, kinds: String, query: String, limit: i64, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("kinds", &kinds);
            d.put_string("query", &query);
            d.put_int("limit", limit);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("rmyhtz1a1d062caa1m4", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xxnqrs1a1d063005aq6", d).get_object("a")
        }

    }
}

pub mod dudeapi {
    pub mod dudeapi {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn character(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("zxsmqt19938ad344em46", d).get_object("a")
        }

        pub fn characters() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ptjuru199383729del2afd", d).get_array("a")
        }

        pub fn get_all_stats(lora_ids: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lora_ids", &lora_ids);
            ::flowlang::rustcmd::RustCmd::call("lvkhvi199390758dbj1e", d).get_object("a")
        }

        pub fn get_media_upload_url(filename: String, filetype: String, filesize: i64, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_string("filetype", &filetype);
            d.put_int("filesize", filesize);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("oysjmo19953ae9eb9u9cb", d).get_object("a")
        }

        pub fn get_r2_presigned_post(filename: String, filesize: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_int("filesize", filesize);
            ::flowlang::rustcmd::RustCmd::call("xutjtj19954c032a7i259", d).get_object("a")
        }

        pub fn get_user_votes(nn_headers: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("nn_headers", nn_headers);
            ::flowlang::rustcmd::RustCmd::call("zgstnn19938cca6cbx36", d).get_object("a")
        }

        pub fn is_upload_done(uid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uid", &uid);
            ::flowlang::rustcmd::RustCmd::call("igvwsx199451df7can3b", d).get_object("a")
        }

        pub fn login(username: String, password: String, create: bool, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("username", &username);
            d.put_string("password", &password);
            d.put_boolean("create", create);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("moyzyq1993dea2a5dl656", d).get_object("a")
        }

        pub fn logout(nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("qrqzhu1993de924c5s651", d).get_string("a")
        }

        pub fn r2_complete_multipart_upload(key: String, uploadId: String, parts: DataArray, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("key", &key);
            d.put_string("uploadId", &uploadId);
            d.put_array("parts", parts);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("kkpjxz19954108e84vbb", d).get_object("a")
        }

        pub fn r2_get_multipart_presigned_url(key: String, uploadId: String, partNumber: i64, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("key", &key);
            d.put_string("uploadId", &uploadId);
            d.put_int("partNumber", partNumber);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("roqqzs19954b0d9c5k234", d).get_object("a")
        }

        pub fn r2_start_multipart_upload(filename: String, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("npthvy19953c9d61fg1e", d).get_object("a")
        }

        pub fn sessioninfo(nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("kqhgkn1993dda2b44t62d", d).get_object("a")
        }

        pub fn start_upload(filename: String, filesize: i64, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_int("filesize", filesize);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("rljzyw19944f461ebjd2", d).get_string("a")
        }

        pub fn tags(id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("wqgthn19938bb98f5r26", d).get_object("a")
        }

        pub fn update_character_entity(character_data: DataObject, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("character_data", character_data);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("guvsnj1994355d9e6w64d", d).get_object("a")
        }

        pub fn update_lora_post(character_id: String, lora_id: String, lora_name: String, base_model: String, trigger_words: String, description: String, media: DataArray, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("character_id", &character_id);
            d.put_string("lora_id", &lora_id);
            d.put_string("lora_name", &lora_name);
            d.put_string("base_model", &base_model);
            d.put_string("trigger_words", &trigger_words);
            d.put_string("description", &description);
            d.put_array("media", media);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("txhwol1993f52e9aew3f", d).get_object("a")
        }

        pub fn update_media_order(character_id: String, lora_id: String, new_media_order: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("character_id", &character_id);
            d.put_string("lora_id", &lora_id);
            d.put_array("new_media_order", new_media_order);
            ::flowlang::rustcmd::RustCmd::call("iwpvmt19924098ab0taaa", d).get_object("a")
        }

        pub fn upload_chunk(upload_id: String, chunk_index: i64, chunk_data: String) -> String {
            let mut d = DataObject::new();
            d.put_string("upload_id", &upload_id);
            d.put_int("chunk_index", chunk_index);
            d.put_string("chunk_data", &chunk_data);
            ::flowlang::rustcmd::RustCmd::call("hgiutm19945125d3fr1f", d).get_string("a")
        }

        pub fn vote(category: String, nn_headers: Data, lora: String, value: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("category", &category);
            d.set_property("nn_headers", nn_headers);
            d.put_string("lora", &lora);
            d.put_int("value", value);
            ::flowlang::rustcmd::RustCmd::call("mzyups1991f6de270z1f1", d).get_object("a")
        }

        pub fn delete_lora(character_id: String, lora_id: String, nn_session: DataObject) -> bool {
            let mut d = DataObject::new();
            d.put_string("character_id", &character_id);
            d.put_string("lora_id", &lora_id);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("iujkhk1998d94bfccn116", d).get_boolean("a")
        }

    }
}

pub mod files {
    pub mod files {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_dir(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("ortlrv1a1acf70b79i47", d).get_object("a")
        }

        pub fn propfind(path: String, href_prefix: String, depth: String, request_xml: String) -> String {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            d.put_string("href_prefix", &href_prefix);
            d.put_string("depth", &depth);
            d.put_string("request_xml", &request_xml);
            ::flowlang::rustcmd::RustCmd::call("lkrnty1a1ad082598jc4", d).get_string("a")
        }

        pub fn get_file(path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("xoxynz1a1ad08644cwc7", d).get_string("a")
        }

        pub fn make_collection(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("mxzpit1a1ad1915b1v1ac", d).get_object("a")
        }

        pub fn delete_path(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("mlkrim1a1ad195821n1af", d).get_object("a")
        }

        pub fn put_file(path: String, content: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            d.set_property("content", content);
            ::flowlang::rustcmd::RustCmd::call("hhyigz1a1ad1c6753s1d7", d).get_object("a")
        }

        pub fn dav(nn_method: String, nn_path: String, nn_headers: DataObject, nn_body: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_method", &nn_method);
            d.put_string("nn_path", &nn_path);
            d.put_object("nn_headers", nn_headers);
            d.set_property("nn_body", nn_body);
            ::flowlang::rustcmd::RustCmd::call("lsknnh1a1ae3844ebuc9", d).get_object("a")
        }

        pub fn resolve_path(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("znqlyo1a1ae6442f0g14", d).get_object("a")
        }

        pub fn dav_tree(operation: String, source: String, destination: String, overwrite: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("operation", &operation);
            d.put_string("source", &source);
            d.put_string("destination", &destination);
            d.put_string("overwrite", &overwrite);
            ::flowlang::rustcmd::RustCmd::call("uzhykj1a1b0eade9fg63f", d).get_object("a")
        }

        pub fn start_upload(path: String, size: i64, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            d.put_int("size", size);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("uwyhth1a1b356053di5e8", d).get_object("a")
        }

        pub fn write_upload_chunk(upload_id: String, offset: i64, nn_sessionid: String, nn_body: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("upload_id", &upload_id);
            d.put_int("offset", offset);
            d.put_string("nn_sessionid", &nn_sessionid);
            d.set_property("nn_body", nn_body);
            ::flowlang::rustcmd::RustCmd::call("rgzlkk1a1b3561000n5ea", d).get_object("a")
        }

        pub fn finish_upload(upload_id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("upload_id", &upload_id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("timmwu1a1b35702bbq5ee", d).get_object("a")
        }

        pub fn abort_upload(upload_id: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("upload_id", &upload_id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("povzlx1a1b3570d1ex5f0", d).get_object("a")
        }

    }
}

pub mod fillmore {
    pub mod fillmore {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn authorize_store_download(pub_key: String, store_id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("pub_key", &pub_key);
            d.put_string("store_id", &store_id);
            ::flowlang::rustcmd::RustCmd::call("kuirmy19605c4c036j12f", d).get_string("a")
        }

        pub fn authorize_store_upload(pub_key: String) -> String {
            let mut d = DataObject::new();
            d.put_string("pub_key", &pub_key);
            ::flowlang::rustcmd::RustCmd::call("rjkuxu19605afb230hf0", d).get_string("a")
        }

        pub fn check_if_paused() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uomxyj1946cb84b28l62", d).get_object("a")
        }

        pub fn check_queue(tasks: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("tasks", tasks);
            ::flowlang::rustcmd::RustCmd::call("jrptzg194ed145660h40", d).get_object("a")
        }

        pub fn do_synchronous(job: DataObject, parentlog: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_array("parentlog", parentlog);
            ::flowlang::rustcmd::RustCmd::call("wjogzs19534d621eeu17", d).get_object("a")
        }

        pub fn gudrun_upload(jobid: String, file: String, fname: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("file", &file);
            d.put_string("fname", &fname);
            ::flowlang::rustcmd::RustCmd::call("gknspy18d9a4e9409s92", d).get_boolean("a")
        }

        pub fn info() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hzgqwg1959c309237k5a5", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lpptju18d95581943ue3", d).get_object("a")
        }

        pub fn launch_runpod(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("mgrjvr1962ac3bbdepe2", d).get_object("a")
        }

        pub fn oneshot_progress(data: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("snvmoi18d956b077at113", d).get_object("a")
        }

        pub fn oneshot_upload(jobid: String, filename: String, uuid: String, streamid: i64) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("filename", &filename);
            d.put_string("uuid", &uuid);
            d.put_int("streamid", streamid);
            ::flowlang::rustcmd::RustCmd::call("jxsmjg18d956ce475g11a", d).get_boolean("a")
        }

        pub fn pause(pause: bool, allowone: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_boolean("pause", pause);
            d.put_boolean("allowone", allowone);
            ::flowlang::rustcmd::RustCmd::call("vupxsh1946c67ba79o5b4", d).get_object("a")
        }

        pub fn raw() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("woxywl196365f8af1n5f1", d).get_object("a")
        }

        pub fn rip() -> i64 {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("holvlp19119c26565le", d).get_int("a")
        }

        pub fn prune() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tyvpty19cee8b425aq208", d).get_string("a")
        }

    }
    pub mod queue {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn add_job(job: DataObject) -> bool {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("wlxlps194ebe4accaje8", d).get_boolean("a")
        }

        pub fn get_next(tasks: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("tasks", tasks);
            ::flowlang::rustcmd::RustCmd::call("jpwmmy194ec4eede0h1d6", d).get_object("a")
        }

        pub fn get_queue(name: String, _do_not_use_: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("_do_not_use_", &_do_not_use_);
            ::flowlang::rustcmd::RustCmd::call("vyonpg194ebccb895pb0", d).get_array("a")
        }

        pub fn synchronous_job(job: DataObject, parentlog: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_array("parentlog", parentlog);
            ::flowlang::rustcmd::RustCmd::call("ownzur1953468c7b6w915", d).get_object("a")
        }

    }
    pub mod jobs {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn launch_worker(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("hzxlqh195a008419bk1c", d).get_object("a")
        }

        pub fn merge_loras(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("mxotri19773b680ddh2d", d).get_object("a")
        }

        pub fn video_to_lora(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("iwgkgz1958b602464w1c4", d).get_object("a")
        }

        pub fn oneshot(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("hpovqp19c92292802o2da", d).get_object("a")
        }

        pub fn lora_to_mhm(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("tnppoo1a0a9d501f7j1", d).get_object("a")
        }

        pub fn test_mhm_retry_policy() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uqyzwj1a1ccf47411v1", d).get_object("a")
        }

        pub fn test_pose_control_step() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ptgvvv1a1da6e2694v7", d).get_object("a")
        }

        pub fn route_standalone(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ykgkgg1a1db114d6bp1", d).get_string("a")
        }

        pub fn test_gpu_choice() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ihwmgi1a1e00073aey13", d).get_object("a")
        }

        pub fn launcher_poll() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ljipvn1a1e027ae76r3", d).get_object("a")
        }

        pub fn test_launcher_claim() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vtszvn1a1e02826b8w6", d).get_object("a")
        }

        pub fn test_runpod_v2() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rtoyhh1a1e603376em3", d).get_object("a")
        }

    }
}

pub mod flowfixtures {
    pub mod callees {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod genmore {
    pub mod common {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn add_info_to_png(png: String, info: DataObject) -> bool {
            let mut d = DataObject::new();
            d.put_string("png", &png);
            d.put_object("info", info);
            ::flowlang::rustcmd::RustCmd::call("lnulwp195e86d5a90q59", d).get_boolean("a")
        }

        pub fn build_archive(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("hiiqxs195de3ab57bu3b1", d).get_object("a")
        }

        pub fn default_bad_tags() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("njnlyo195dd7075f9j1e5", d).get_array("a")
        }

        pub fn download_checkpoint(checkpoint: String) -> String {
            let mut d = DataObject::new();
            d.put_string("checkpoint", &checkpoint);
            ::flowlang::rustcmd::RustCmd::call("tkviqz195e2ccd7f3u2f6", d).get_string("a")
        }

        pub fn download_lora(lora_id: String, store_id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lora_id", &lora_id);
            d.put_string("store_id", &store_id);
            ::flowlang::rustcmd::RustCmd::call("jlsuui195dd6e3574w1dd", d).get_string("a")
        }

        pub fn install_realesrgan() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("oozvmq195dd9d0bd5r253", d).get_object("a")
        }

        pub fn parse_tags(tags: DataObject, bad_tags: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("tags", tags);
            d.put_array("bad_tags", bad_tags);
            ::flowlang::rustcmd::RustCmd::call("uqiwlg1977adc5af8w2f2", d).get_object("a")
        }

        pub fn pg_bad_tags() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wgjxlq195dd715c21w1ea", d).get_array("a")
        }

        pub fn quantize(safetensors_path: String, gguf_path: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("safetensors_path", &safetensors_path);
            d.put_string("gguf_path", &gguf_path);
            ::flowlang::rustcmd::RustCmd::call("sysplj197abd7bcddtd7", d).get_boolean("a")
        }

        pub fn read_lora_tags(lora: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lora", &lora);
            ::flowlang::rustcmd::RustCmd::call("gpqkol195dd73f84ar1f2", d).get_object("a")
        }

        pub fn sha256sum(path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("ujkqht195e871daa8x69", d).get_string("a")
        }

        pub fn tags_to_prompt(o: DataObject, trigger: String, gender: String, num_tags: i64, random: bool) -> String {
            let mut d = DataObject::new();
            d.put_object("o", o);
            d.put_string("trigger", &trigger);
            d.put_string("gender", &gender);
            d.put_int("num_tags", num_tags);
            d.put_boolean("random", random);
            ::flowlang::rustcmd::RustCmd::call("kulxum1977ad9c4f7x2e9", d).get_string("a")
        }

        pub fn upscale(image: String, width: i64, height: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("image", &image);
            d.put_int("width", width);
            d.put_int("height", height);
            ::flowlang::rustcmd::RustCmd::call("okozkm195dec8d39dv126", d).get_object("a")
        }

        pub fn upscale_dir(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("jnzupn195e863fb5ct41", d).get_object("a")
        }

        pub fn upscaler_compact() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nqwwgn195dee500b7i166", d).get_object("a")
        }

        pub fn upscaler_esrgan() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jlhnyj195dee5dbebt16b", d).get_object("a")
        }

        pub fn upscaler_realesrgan() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("gnpvqs195dee6cd9cr170", d).get_object("a")
        }

        pub fn write_lora_tags(lora_path: String, tags: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lora_path", &lora_path);
            d.put_object("tags", tags);
            ::flowlang::rustcmd::RustCmd::call("ouywjj19774a75f04o244", d).get_object("a")
        }

        pub fn write_png_info(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("lymkiy195e8702242l62", d).get_object("a")
        }

        pub fn get_gpu_name() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jmlmik19d10c92bffx5c", d).get_string("a")
        }

        pub fn install_spandrel() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tivuqo19e5b8fa5f8pa21", d).get_object("a")
        }

        pub fn upscaler_spandrel(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("voziuk19e5baffa2axc0c", d).get_object("a")
        }

        pub fn upscale_dir_spandrel(dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            ::flowlang::rustcmd::RustCmd::call("lwygwn19ee71bec69q585", d).get_object("a")
        }

        pub fn install_aitk() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sqijpg1a233e9d620vd", d).get_object("a")
        }

    }
    pub mod ernie {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qnugzn19db260b817p326", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("rukzss19db2639df5p330", d).get_object("a")
        }

    }
    pub mod flux {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ygsjvv195e2812487s241", d).get_object("a")
        }

        pub fn generate_batch(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("livqzr197b6b9dc9dp36", d).get_object("a")
        }

        pub fn generate_clip(jobid: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("glmuxt197b70cfdd1j8d", d).get_boolean("a")
        }

        pub fn generate_flash_attn() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vlyvrp197b74f413do17", d).get_object("a")
        }

        pub fn generate_latents(jobid: String, quantized: bool, width: i64, height: i64, cfg: f64, steps: i64, seed: i64) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_boolean("quantized", quantized);
            d.put_int("width", width);
            d.put_int("height", height);
            d.put_float("cfg", cfg);
            d.put_int("steps", steps);
            d.put_int("seed", seed);
            ::flowlang::rustcmd::RustCmd::call("juivvy197b750cd13g1d", d).get_boolean("a")
        }

        pub fn generate_quantized(job: DataObject) -> bool {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("yxqojp197abb3e1d7u86", d).get_boolean("a")
        }

        pub fn generate_t5(jobid: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("zmghum197b6cf94b5g69", d).get_boolean("a")
        }

        pub fn get_basemodel() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tqqjlj197b6e3cdc5k2e", d).get_string("a")
        }

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pwsmkz195e27758fbx228", d).get_object("a")
        }

        pub fn install_klein() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pvkzpn19cecd3b81cx4b5", d).get_object("a")
        }

        pub fn merge(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xwvpqz1977eafebbfz6c", d).get_object("a")
        }

        pub fn merge_to_basemodel(jobid: String, lora_ids: DataArray, lora_scales: DataArray) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_array("lora_ids", lora_ids);
            d.put_array("lora_scales", lora_scales);
            ::flowlang::rustcmd::RustCmd::call("jnjzhu197b6089976i57", d).get_string("a")
        }

        pub fn quantize_basemodel(jobid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("pwvury197b69aabf4t23", d).get_string("a")
        }

        pub fn render_latents(jobid: String, width: i64, height: i64, cfg: f64, steps: i64, seed: i64) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_int("width", width);
            d.put_int("height", height);
            d.put_float("cfg", cfg);
            d.put_int("steps", steps);
            d.put_int("seed", seed);
            ::flowlang::rustcmd::RustCmd::call("jjukjl197b8888847j31", d).get_boolean("a")
        }

        pub fn generate_klein(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("otswkt19cece2768dg5af", d).get_object("a")
        }

    }
    pub mod genmore {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn combine_loras(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("joygtt19773c188b7p48", d).get_object("a")
        }

        pub fn dataset_to_nsfw_src_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("rxoqtg19b7f6e5c4bx91", d).get_object("a")
        }

        pub fn generate_images(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("mnuilr195d92c2c1cj13e", d).get_object("a")
        }

        pub fn generate_prompts(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("lmzjnt195dd670012i1c3", d).get_object("a")
        }

        pub fn lora_to_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ropgmg1977994100an13", d).get_object("a")
        }

        pub fn install_promptgen() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("umslgn19d348bd3d5t5bd", d).get_object("a")
        }

        pub fn make_dataset_nsfw(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("nsoyyz19fc1f77b52y83d", d).get_object("a")
        }

        pub fn install_image_edit() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("shosru19fc2e3d9ffm44", d).get_object("a")
        }

        pub fn image_edit(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("qptrls1a10767f55exc33", d).get_object("a")
        }

        pub fn dataset_edit(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("tziolu1a1078325f8gc70", d).get_object("a")
        }

        pub fn test_control_job() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kjlxro1a1da688d79z7", d).get_object("a")
        }

    }
    pub mod hunyuan {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mjkjlr195dd976eedh244", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("igullg195dda41a7fp266", d).get_object("a")
        }

    }
    pub mod ideogram4 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tlhijo19f05e2874dy1024", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("nxihwv19f089c88a7n1643", d).get_object("a")
        }

    }
    pub mod llm {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn generate_text(prompt: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("prompt", &prompt);
            ::flowlang::rustcmd::RustCmd::call("pykyim195dd6a8e73j1ce", d).get_object("a")
        }

        pub fn generate_text_sync(prompt: String) -> String {
            let mut d = DataObject::new();
            d.put_string("prompt", &prompt);
            ::flowlang::rustcmd::RustCmd::call("gwmgln195dd6b9374i1d3", d).get_string("a")
        }

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ozltqq195da1dfa4bib7", d).get_object("a")
        }

        pub fn load() -> bool {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("trprzy195da6f9a5bq16c", d).get_boolean("a")
        }

        pub fn unload() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vnhiqy195da736d32h178", d).get_object("a")
        }

    }
    pub mod ltx2 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jxihkq19c42d8e231q64b", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ztogpx19c43760b11v8a", d).get_object("a")
        }

    }
    pub mod qweni {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("txrnir1996447dfd7u98", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("snzztu199644d193eiaa", d).get_object("a")
        }

    }
    pub mod sdxl {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("twrkom195e2c888ffs2e5", d).get_object("a")
        }

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("gjtgxy195e28e7ce2x262", d).get_object("a")
        }

        pub fn merge(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("iunplh1977402fc0avda", d).get_object("a")
        }

    }
    pub mod wan {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("giwspj1964973187fh95", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("myonlo1964974aaebp9b", d).get_object("a")
        }

    }
    pub mod wan22 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("joulym198f10cb858hcb1", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("gjpurw198f10e2549gcc9", d).get_object("a")
        }

    }
    pub mod zimg {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xxjsor19af5170586v2f8", d).get_object("a")
        }

        pub fn image_replace(src_dir: String, dest_dir: String, work_dir: String, subject: String, to_replace: String, replace_with: String, color_source: String, log: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("src_dir", &src_dir);
            d.put_string("dest_dir", &dest_dir);
            d.put_string("work_dir", &work_dir);
            d.put_string("subject", &subject);
            d.put_string("to_replace", &to_replace);
            d.put_string("replace_with", &replace_with);
            d.put_string("color_source", &color_source);
            d.put_array("log", log);
            ::flowlang::rustcmd::RustCmd::call("pxjmim19b7ed5f296sc8", d).get_object("a")
        }

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("psqmui19af5149445z2f0", d).get_object("a")
        }

        pub fn install_image_replace() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lntrho19b7e700c19j739", d).get_object("a")
        }

        pub fn face_swap(src_dir: String, dest_dir: String, work_dir: String, target_person: String, lora_path: String, trigger_word: String, log: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("src_dir", &src_dir);
            d.put_string("dest_dir", &dest_dir);
            d.put_string("work_dir", &work_dir);
            d.put_string("target_person", &target_person);
            d.put_string("lora_path", &lora_path);
            d.put_string("trigger_word", &trigger_word);
            d.put_array("log", log);
            ::flowlang::rustcmd::RustCmd::call("zzpwiz19d0203bc2ai778", d).get_object("a")
        }

    }
    pub mod krea2 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tqztjs19f4c1a6b19he4", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("onhisw19f4c21d2d9rf8", d).get_object("a")
        }

        pub fn install_control() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zxjoyg1a1da5c445an1", d).get_object("a")
        }

    }
    pub mod moss {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("umvuiw1a173a7a1d3k1c6", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xvtmus1a173a82034p1c9", d).get_object("a")
        }

    }
    pub mod h3img {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qtihmg1a233ea5520q10", d).get_object("a")
        }

        pub fn generate(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("qvpmsn1a233eaf590p13", d).get_object("a")
        }

    }
}

pub mod grabmore {
    pub mod grabmore {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn crop_raw(workdir: String, threshold: f64, num_threads: i64, ref_img: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("workdir", &workdir);
            d.put_float("threshold", threshold);
            d.put_int("num_threads", num_threads);
            d.set_property("ref_img", ref_img);
            ::flowlang::rustcmd::RustCmd::call("kwvvkg1919ea53d88p7ef", d).get_object("a")
        }

        pub fn download_from_store(dir: String, upload_ids: DataArray) -> String {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_array("upload_ids", upload_ids);
            ::flowlang::rustcmd::RustCmd::call("yvitxp194fb1c0bdaq124", d).get_string("a")
        }

        pub fn download_video(url: String, dir: String, max_downloads: i64, upload_ids: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            d.put_string("dir", &dir);
            d.put_int("max_downloads", max_downloads);
            d.put_array("upload_ids", upload_ids);
            ::flowlang::rustcmd::RustCmd::call("jjwngv1916c2a405eu329", d).get_object("a")
        }

        pub fn extract_raw(workdir: String, fps: f64, num_threads: i64, clean: bool, target_count: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("workdir", &workdir);
            d.put_float("fps", fps);
            d.put_int("num_threads", num_threads);
            d.put_boolean("clean", clean);
            d.put_int("target_count", target_count);
            ::flowlang::rustcmd::RustCmd::call("pmkpqj1916c3970acy351", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qxquzu1934fd1e5b3i6ec", d).get_object("a")
        }

        pub fn instagram_to_dataset(channel: String, count: i64, crop: bool, tag: bool, trigger: String) -> String {
            let mut d = DataObject::new();
            d.put_string("channel", &channel);
            d.put_int("count", count);
            d.put_boolean("crop", crop);
            d.put_boolean("tag", tag);
            d.put_string("trigger", &trigger);
            ::flowlang::rustcmd::RustCmd::call("niwztk193b77c7e32r38", d).get_string("a")
        }

        pub fn media_info(filename: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            ::flowlang::rustcmd::RustCmd::call("gkpvjo1916c30a7c7w33a", d).get_object("a")
        }

        pub fn python_require(requirements: DataArray) -> String {
            let mut d = DataObject::new();
            d.put_array("requirements", requirements);
            ::flowlang::rustcmd::RustCmd::call("xlvjwl193b2f2499bx9fb", d).get_string("a")
        }

        pub fn url_to_dataset(url: String, trigger: String, crop: bool, tag: bool, upload_ids: DataArray) -> String {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            d.put_string("trigger", &trigger);
            d.put_boolean("crop", crop);
            d.put_boolean("tag", tag);
            d.put_array("upload_ids", upload_ids);
            ::flowlang::rustcmd::RustCmd::call("jqmozw1916c23d998t318", d).get_string("a")
        }

        pub fn oneshot_data(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("yzvsvm19c99cc298aj4c", d).get_object("a")
        }

    }
    pub mod imageproc {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn crop_and_sort() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xkygrg1919eadb21et806", d).get_object("a")
        }

        pub fn prepare_dataset(workdir: String, num_steps: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("workdir", &workdir);
            d.put_int("num_steps", num_steps);
            ::flowlang::rustcmd::RustCmd::call("pkshih1921b8e6ea5u62", d).get_object("a")
        }

    }
    pub mod selenium {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mmxmln193b2ee8a7at9ef", d).get_string("a")
        }

    }
    pub mod tag {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install_tag() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kothns19c246ba45fi51", d).get_object("a")
        }

        pub fn tag(dir: String, trigger: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("trigger", &trigger);
            ::flowlang::rustcmd::RustCmd::call("pmuuwj1924389c1f6g4f88", d).get_object("a")
        }

        pub fn load_dataset_tags(dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            ::flowlang::rustcmd::RustCmd::call("mymphw19c24be520ar71", d).get_object("a")
        }

    }
    pub mod tasks {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn build_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("lmrioy1952fddfe3dye2", d).get_object("a")
        }

        pub fn build_src_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ijylrt1952f253939zce", d).get_object("a")
        }

        pub fn clean(job: DataObject) -> bool {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("plkurx198ab2d56dbo1141", d).get_boolean("a")
        }

        pub fn crop(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("yuhtgw1952fa90053p67", d).get_object("a")
        }

        pub fn download(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("kxjzyk19500d55ccen96", d).get_object("a")
        }

        pub fn download_from_instagram(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ryigwv1955827d2b5y2e3", d).get_object("a")
        }

        pub fn download_from_instagram_with_selenium(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("nroqmg19591a2b69ei46a", d).get_object("a")
        }

        pub fn download_from_store(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("lwpgjy194fb20dda9k131", d).get_object("a")
        }

        pub fn download_from_url(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("onlrgl194fcc2fff0o76", d).get_object("a")
        }

        pub fn extract(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xiinkx19500df5262z16", d).get_object("a")
        }

        pub fn instagram_to_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("huvoiz19558529026i344", d).get_object("a")
        }

        pub fn instagram_to_dataset_with_selenium(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("hrznhz19591b1114eo48c", d).get_object("a")
        }

        pub fn instagram_to_src_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ygxlwt1959a712925y1b9", d).get_object("a")
        }

        pub fn instagram_to_src_dataset_with_selenium(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("yyshtv19595216576oc62", d).get_object("a")
        }

        pub fn media_to_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("vwnkjt1952f69afd9s171", d).get_object("a")
        }

        pub fn media_to_src_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("gutrst1952fa7476dg61", d).get_object("a")
        }

        pub fn src_dataset_to_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("lnnulg195ab5f4f36h97", d).get_object("a")
        }

        pub fn tag(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xiujot1952fc1db3ewa1", d).get_object("a")
        }

        pub fn import_lora(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ugwquh1a0ed2d2e4ct3c", d).get_object("a")
        }

    }
    pub mod videoproc {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn extract_all_frames(video_files: DataArray, frames_root: String, fps: f64) -> bool {
            let mut d = DataObject::new();
            d.put_array("video_files", video_files);
            d.put_string("frames_root", &frames_root);
            d.put_float("fps", fps);
            ::flowlang::rustcmd::RustCmd::call("lnvzjg19c00a3930aq33", d).get_boolean("a")
        }

        pub fn extract_raw_frames(video_files: DataArray, frames_dir: String, output_dir: String, fps: f64, target_image_count: i64) -> String {
            let mut d = DataObject::new();
            d.put_array("video_files", video_files);
            d.put_string("frames_dir", &frames_dir);
            d.put_string("output_dir", &output_dir);
            d.put_float("fps", fps);
            d.put_int("target_image_count", target_image_count);
            ::flowlang::rustcmd::RustCmd::call("ntxpvr19c203276a4r4a", d).get_string("a")
        }

        pub fn extract_segments(video_files: DataArray, ref_img_path: String, output_dir: String, frames_dir: String, fps: f64, max_total_duration: f64, max_clip: f64, is_strict: bool) -> DataArray {
            let mut d = DataObject::new();
            d.put_array("video_files", video_files);
            d.put_string("ref_img_path", &ref_img_path);
            d.put_string("output_dir", &output_dir);
            d.put_string("frames_dir", &frames_dir);
            d.put_float("fps", fps);
            d.put_float("max_total_duration", max_total_duration);
            d.put_float("max_clip", max_clip);
            d.put_boolean("is_strict", is_strict);
            ::flowlang::rustcmd::RustCmd::call("xnpmwh19be5b15c38r22f", d).get_array("a")
        }

        pub fn generate_auto_reference(frames_dir: String, root: String, input_ref: Data) -> String {
            let mut d = DataObject::new();
            d.put_string("frames_dir", &frames_dir);
            d.put_string("root", &root);
            d.set_property("input_ref", input_ref);
            ::flowlang::rustcmd::RustCmd::call("tzrljv19c0080c958m62", d).get_string("a")
        }

        pub fn prepare_source_video(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("purvvp19bffe75b63n19e1", d).get_object("a")
        }

    }
}

pub mod gudrun {
    pub mod active {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod admin {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_jobs(include_done: bool) -> DataArray {
            let mut d = DataObject::new();
            d.put_boolean("include_done", include_done);
            ::flowlang::rustcmd::RustCmd::call("ttprrx19290fbecean997", d).get_array("a")
        }

        pub fn make_job_done(jobid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("hguwll1929704f401y2fe", d).get_string("a")
        }

        pub fn read_last_3_days_job_data() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hmxujm1973121cc01p1cc", d).get_array("a")
        }

        pub fn refund_job(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("pwmwwy19297bf3f59w19b", d).get_string("a")
        }

        pub fn resubmit(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("tkkwol194dc3ad91cq673", d).get_object("a")
        }

        pub fn set_job_error(jobid: String, errorcode: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("errorcode", &errorcode);
            ::flowlang::rustcmd::RustCmd::call("gisowm19297acb02bm16f", d).get_string("a")
        }

        pub fn update_job(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ijgrkv198c7bfeb1fsa21", d).get_object("a")
        }

    }
    pub mod advanced {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod blank {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod blog {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod contact {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn dm(msg: DataObject, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_object("msg", msg);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("oxjvuw193dc1a28bbl56d", d).get_string("a")
        }

    }
    pub mod dataset {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn thumbnails(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("sxvmtw19dd52c5a04y5e", d).get_string("a")
        }

    }
    pub mod download_button {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod earlyaccess {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod example {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod faq {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod file_upload {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn is_upload_done(uid: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("uid", &uid);
            ::flowlang::rustcmd::RustCmd::call("lyuvlh1950bcd58b0sf7", d).get_boolean("a")
        }

        pub fn start_upload(filename: String, filesize: i64, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_int("filesize", filesize);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("uwswok1934b73fd5bxbe", d).get_string("a")
        }

        pub fn upload_chunk(upload_id: String, chunk_index: i64, chunk_data: String) -> String {
            let mut d = DataObject::new();
            d.put_string("upload_id", &upload_id);
            d.put_int("chunk_index", chunk_index);
            d.put_string("chunk_data", &chunk_data);
            ::flowlang::rustcmd::RustCmd::call("zzvzxl1934b7a4994wcf", d).get_string("a")
        }

    }
    pub mod footer {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod gudrun {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn attach(jobid: String, filename: String, uuid: String, streamid: i64) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("filename", &filename);
            d.put_string("uuid", &uuid);
            d.put_int("streamid", streamid);
            ::flowlang::rustcmd::RustCmd::call("jhhjzv18d3c130709s79", d).get_boolean("a")
        }

        pub fn balance(nn_sessionid: String) -> i64 {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("vqggnm18ce0962f77h41", d).get_int("a")
        }

        pub fn calculate_price(job: DataObject) -> i64 {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("rwjslg1929792650ey132", d).get_int("a")
        }

        pub fn dataset_thumbnails(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("xstyok19ddabea7c9u138", d).get_string("a")
        }

        pub fn deletemyaccount(nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("usojnh196681eab3es1ba", d).get_string("a")
        }

        pub fn download(storeid: String, jobid: String, extension: String) -> String {
            let mut d = DataObject::new();
            d.put_string("storeid", &storeid);
            d.put_string("jobid", &jobid);
            d.put_string("extension", &extension);
            ::flowlang::rustcmd::RustCmd::call("tnhvhp18f5dd70d61o17", d).get_string("a")
        }

        pub fn finish(id: String, tk: String, data: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("tk", &tk);
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("nknijq18ccd24461dqc", d).get_string("a")
        }

        pub fn hold(id: String, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("hrhgqy18cdff1d4f3j150", d).get_string("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uurxvo18ccd09cff1o14d", d).get_object("a")
        }

        pub fn job(permalink: String, jobid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("permalink", &permalink);
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("ohvjth18cdb5eee1dr62", d).get_object("a")
        }

        pub fn jobs(permalink: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("permalink", &permalink);
            ::flowlang::rustcmd::RustCmd::call("skxphp18cdb5ca51eg5a", d).get_object("a")
        }

        pub fn join(nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("nzsywz18cdf79f2f6m44", d).get_string("a")
        }

        pub fn loras(nn_sessionid: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("rgsvtv18cf62e36d7m54", d).get_array("a")
        }

        pub fn permalink(nn_path: String, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_path", &nn_path);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("juovhm18cdf27b025z4e", d).get_string("a")
        }

        pub fn progress(id: String, tk: String, data: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("tk", &tk);
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("myqswi18cd7a0dc5em55", d).get_string("a")
        }

        pub fn rebuild_index() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tgvhhv195905f1806p196", d).get_object("a")
        }

        pub fn register(uuid: String, pubkey: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("pubkey", &pubkey);
            ::flowlang::rustcmd::RustCmd::call("oiwrol18ccd038193h128", d).get_object("a")
        }

        pub fn resubmit(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("kushyt194dc0b4720t603", d).get_object("a")
        }

        pub fn status(nn_sessionid: String, permalink: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            d.put_string("permalink", &permalink);
            ::flowlang::rustcmd::RustCmd::call("nswhhx18d12bca315y536", d).get_object("a")
        }

        pub fn submit(job: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("wwlmgg18ccd07a0e4m140", d).get_object("a")
        }

        pub fn task(id: String, tk: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("tk", &tk);
            ::flowlang::rustcmd::RustCmd::call("qshnui18ccd050345u133", d).get_object("a")
        }

        pub fn withdraw(amt: i64, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_int("amt", amt);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("kvxsox191d313ecf4s209", d).get_string("a")
        }

        pub fn dataset_files(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("jxtjpn19ddabffd93k13e", d).get_string("a")
        }

        pub fn dataset_update(payload: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("payload", payload);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("lzpspi1a0341ec531v1", d).get_object("a")
        }

        pub fn dataset_captions(jobid: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("whssht1a03e666a7bh1", d).get_object("a")
        }

        pub fn logout(nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("tlzxtg1a12fcc4c35s13d", d).get_string("a")
        }

        pub fn google_signin(sub: String, email: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("sub", &sub);
            d.put_string("email", &email);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("qrhqtg1a13a2b6cb2r161e", d).get_object("a")
        }

        pub fn google_unlink(nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("nrmklr1a14eebbe4eg10f", d).get_object("a")
        }

        pub fn google_login(nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("khvmuq1a1594909fcs222", d).get_string("a")
        }

        pub fn google_callback(code: Data, state: String, error: Data, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.set_property("code", code);
            d.put_string("state", &state);
            d.set_property("error", error);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("gilwkw1a159755187u292", d).get_string("a")
        }

        pub fn establish(permalink: String) -> String {
            let mut d = DataObject::new();
            d.put_string("permalink", &permalink);
            ::flowlang::rustcmd::RustCmd::call("plupvu1a1694f5313q1", d).get_string("a")
        }

        pub fn characters(nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("kpssvl1a17f085a87t65a", d).get_object("a")
        }

        pub fn character_save(nn_sessionid: String, character: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            d.put_object("character", character);
            ::flowlang::rustcmd::RustCmd::call("kiwrmu1a17f08b7d7s65d", d).get_object("a")
        }

        pub fn character_portrait(nn_sessionid: String, id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("xjxqki1a17f08cc66g65f", d).get_string("a")
        }

        pub fn test_likeness_refund_policy() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rzupxg1a1ccf75132q1", d).get_object("a")
        }

        pub fn test_mhm_source_dataset() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rhomgg1a1d5a366e2q3", d).get_object("a")
        }

        pub fn character_mhm(nn_sessionid: String, id: String, jobid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            d.put_string("id", &id);
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("jngohs1a1da0cbb1dv4", d).get_string("a")
        }

        pub fn test_character_mhm() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wuipyv1a1da0d62dai8", d).get_object("a")
        }

        pub fn test_guided_submit() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wntqnp1a1db069a31i3", d).get_object("a")
        }

    }
    pub mod health {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod history {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod home {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod instagram_to_lora {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod job {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn accept_result_file(jobid: String, streamid: i64) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_int("streamid", streamid);
            ::flowlang::rustcmd::RustCmd::call("qtyytn18d37f397dbn190", d).get_string("a")
        }

        pub fn delete_job(jobid: String, nn_sessionid: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("uvmkgg197bb9a09c9u3d", d).get_boolean("a")
        }

        pub fn info(jobid: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("nwkiyn18cdc6ccb6eu48", d).get_object("a")
        }

        pub fn lookup_storeid(jobid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("wuipgt19087ece744p13", d).get_string("a")
        }

        pub fn lookup_trigger(jobid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("hrkukv19088c10fbeqa5", d).get_string("a")
        }

        pub fn update_job(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("inwuky198c7ad4174x9c2", d).get_object("a")
        }

    }
    pub mod jobs {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_jobs(nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("zyrton18cdc4f2297s23", d).get_object("a")
        }

    }
    pub mod landing {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod list_sessions {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_users() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pzwjkg19c53b7b6c2pd1", d).get_array("a")
        }

        pub fn unload_users() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("svuwsw19c53b91c05re9", d).get_string("a")
        }

        pub fn calculate_job_duration_stats(job_type: String, basemodel: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("job_type", &job_type);
            d.put_string("basemodel", &basemodel);
            ::flowlang::rustcmd::RustCmd::call("sunlzh19c6cc6fc62q286", d).get_object("a")
        }

    }
    pub mod log {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn log_http_begin(timestamp: i64, loc: String, method: String, host: String, path: String, querystring: String, referer: String) -> String {
            let mut d = DataObject::new();
            d.put_int("timestamp", timestamp);
            d.put_string("loc", &loc);
            d.put_string("method", &method);
            d.put_string("host", &host);
            d.put_string("path", &path);
            d.put_string("querystring", &querystring);
            d.put_string("referer", &referer);
            ::flowlang::rustcmd::RustCmd::call("hlukvq1989eafe26bn1a", d).get_string("a")
        }

        pub fn query_http_logs(start_ts: i64, end_ts: i64, group_by: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("start_ts", start_ts);
            d.put_int("end_ts", end_ts);
            d.put_string("group_by", &group_by);
            ::flowlang::rustcmd::RustCmd::call("nunrqg1989ed1dff0z37", d).get_object("a")
        }

    }
    pub mod lora_to_image {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn load_lora_tags(storeid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("storeid", &storeid);
            ::flowlang::rustcmd::RustCmd::call("vrjxum1940e9f8563j269", d).get_object("a")
        }

        pub fn submit(job: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("zrryxt1941580e310v1e", d).get_object("a")
        }

    }
    pub mod merge_loras {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod promo {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn get_promo_list() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ojrngo19755be6657z21", d).get_array("a")
        }

        pub fn submit_promo(lora_id: String, url: String, displayname: String, nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lora_id", &lora_id);
            d.put_string("url", &url);
            d.put_string("displayname", &displayname);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("vmlxyh197555226f2o285", d).get_string("a")
        }

    }
    pub mod promo_admin {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn approve_submission(submission_id: String, img_url: String) -> String {
            let mut d = DataObject::new();
            d.put_string("submission_id", &submission_id);
            d.put_string("img_url", &img_url);
            ::flowlang::rustcmd::RustCmd::call("twyxiq19756fe8456i82", d).get_string("a")
        }

        pub fn decline_submission(submission_id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("submission_id", &submission_id);
            ::flowlang::rustcmd::RustCmd::call("vrvpmz19757004d48n89", d).get_string("a")
        }

        pub fn download_promo_images() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pvjvtl19b18e77d34y8d", d).get_object("a")
        }

        pub fn set_submission_image_url(submission_id: String, img_url: String) -> String {
            let mut d = DataObject::new();
            d.put_string("submission_id", &submission_id);
            d.put_string("img_url", &img_url);
            ::flowlang::rustcmd::RustCmd::call("kltlng1983771e612s83", d).get_string("a")
        }

    }
    pub mod promo_countdown {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select_basemodel {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select_checkpoint {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select_dataset {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select_insta {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select_urls {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod social {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn build_model_csv() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vghwzh19702c0d99du245", d).get_string("a")
        }

        pub fn build_model_index() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vwmthq193564f17b9m5b", d).get_object("a")
        }

        pub fn fetch_all_images() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hzsjsz196fa7ba77eh72", d).get_object("a")
        }

        pub fn fetch_model_data() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vtuggy197039d4143t429", d).get_array("a")
        }

        pub fn list() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("powoit197046ef24br17", d).get_array("a")
        }

        pub fn list_featured() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("otiqos192e3563d01j622", d).get_array("a")
        }

        pub fn list_model_images(version_id: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("version_id", &version_id);
            ::flowlang::rustcmd::RustCmd::call("ksnksn1935537aaeag8aa", d).get_array("a")
        }

        pub fn list_models() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tglzss192de1f9f8ar7d2", d).get_array("a")
        }

        pub fn list_models_with_stats() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vtikii19356be59c0r45", d).get_array("a")
        }

        pub fn set_featured(modelid: String, featured: bool) -> String {
            let mut d = DataObject::new();
            d.put_string("modelid", &modelid);
            d.put_boolean("featured", featured);
            ::flowlang::rustcmd::RustCmd::call("nmntmw192e358d918v62b", d).get_string("a")
        }

    }
    pub mod stats {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn jobs(start: i64, end: i64, exclude: DataArray) -> DataArray {
            let mut d = DataObject::new();
            d.put_int("start", start);
            d.put_int("end", end);
            d.put_array("exclude", exclude);
            ::flowlang::rustcmd::RustCmd::call("rqwlvs1915106f6ebr523", d).get_array("a")
        }

        pub fn pageloads(start: i64, end: i64, step: i64) -> DataArray {
            let mut d = DataObject::new();
            d.put_int("start", start);
            d.put_int("end", end);
            d.put_int("step", step);
            ::flowlang::rustcmd::RustCmd::call("yskyrv18e5299d3d4m181", d).get_array("a")
        }

        pub fn permalinks() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("onrkhn18dd197da4cl227", d).get_array("a")
        }

        pub fn safetensors() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lzwnoq18de66d4f88v1bd", d).get_array("a")
        }

        pub fn sales(start: i64, end: i64, step: i64) -> DataArray {
            let mut d = DataObject::new();
            d.put_int("start", start);
            d.put_int("end", end);
            d.put_int("step", step);
            ::flowlang::rustcmd::RustCmd::call("guuxtt19379355356o632", d).get_array("a")
        }

        pub fn users(start: i64, end: i64) -> DataArray {
            let mut d = DataObject::new();
            d.put_int("start", start);
            d.put_int("end", end);
            ::flowlang::rustcmd::RustCmd::call("hoiuql19337556d0ax37a", d).get_array("a")
        }

    }
    pub mod storytime {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod subject_selector {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod tag_editor {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod tip {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn prepare_tip(jarid: String, tip: String) -> String {
            let mut d = DataObject::new();
            d.put_string("jarid", &jarid);
            d.put_string("tip", &tip);
            ::flowlang::rustcmd::RustCmd::call("jlvjsw199b5d003ebj117", d).get_string("a")
        }

        pub fn tip(txcu: String, tipid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("txcu", &txcu);
            d.put_string("tipid", &tipid);
            ::flowlang::rustcmd::RustCmd::call("khtypp199b0bbc348j31a4", d).get_string("a")
        }

    }
    pub mod tokens {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn my_tipjar_id(nn_sessionid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("nxtlyy199b4ca8653t7a3", d).get_string("a")
        }

    }
    pub mod topnav {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod train {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod video_to_lora {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod select_fileupload {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod lora_to_mhm {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn submit(job: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("horxtz1a0a9d4f19en1", d).get_object("a")
        }

        pub fn load_lora_tags(storeid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("storeid", &storeid);
            ::flowlang::rustcmd::RustCmd::call("simokj1a0a9d4fa42t1", d).get_object("a")
        }

    }
    pub mod select_lora {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod import_lora {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod image_edit {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod profile {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod workspace_page {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod characters {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod traffic {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn report(root: String, days: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("root", &root);
            d.put_int("days", days);
            ::flowlang::rustcmd::RustCmd::call("qngwks1a1cb99ee95v2", d).get_object("a")
        }

    }
}

pub mod hagarmap {
    pub mod hagarmap {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn fetch_layers() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xuwujq1a057976c2al23", d).get_object("a")
        }

    }
}

pub mod hollis {
    pub mod hollis {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ivzzkv19ac0d239dbj735", d).get_object("a")
        }

    }
    pub mod audio {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn cortex() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("oqygpv19b9daa9ec2g46", d).get_object("a")
        }

        pub fn data() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nivmwo19b9d344142x86c", d).get_object("a")
        }

        pub fn perception() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nljigt19b9d50299bi16", d).get_object("a")
        }

        pub fn sensor() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nuitnj19b9d3f80e4u887", d).get_object("a")
        }

        pub fn transcribe() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qoylhr19ba8c31f8dnf7", d).get_object("a")
        }

        pub fn inject(text: String, entity: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("text", &text);
            d.put_string("entity", &entity);
            ::flowlang::rustcmd::RustCmd::call("srpgkg1a0103a67c3x1", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sxspyl1a0103a9670v3", d).get_object("a")
        }

        pub fn transcripts(limit: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("limit", limit);
            ::flowlang::rustcmd::RustCmd::call("lolthi1a010424a55p1", d).get_object("a")
        }

    }
}

pub mod img2mhm {
    pub mod img2mhm {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn fit(photo: String, out_path: String, debug_dir: String, mirror_tta: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_string("out_path", &out_path);
            d.put_string("debug_dir", &debug_dir);
            d.put_boolean("mirror_tta", mirror_tta);
            ::flowlang::rustcmd::RustCmd::call("pxnzll1a08b81d069hb", d).get_object("a")
        }

        pub fn eval(dir: String, out_dir: String, identity: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("out_dir", &out_dir);
            d.put_boolean("identity", identity);
            ::flowlang::rustcmd::RustCmd::call("gxqiml1a08b8698b9o12", d).get_object("a")
        }

        pub fn portrait(filename: String, data_b64: String, mirror_tta: bool, extras: DataArray, body_filename: String, body_b64: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("filename", &filename);
            d.put_string("data_b64", &data_b64);
            d.put_boolean("mirror_tta", mirror_tta);
            d.put_array("extras", extras);
            d.put_string("body_filename", &body_filename);
            d.put_string("body_b64", &body_b64);
            ::flowlang::rustcmd::RustCmd::call("gsngow1a08fce651bo7", d).get_object("a")
        }

        pub fn download(id: String, name: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("oulxsj1a08fcf714el9", d).get_string("a")
        }

        pub fn tune(set_dir: String, max_evals: i64, keys: String, objective: String, dry_run: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("set_dir", &set_dir);
            d.put_int("max_evals", max_evals);
            d.put_string("keys", &keys);
            d.put_string("objective", &objective);
            d.put_boolean("dry_run", dry_run);
            ::flowlang::rustcmd::RustCmd::call("jsskjn1a09029ad79l2b", d).get_object("a")
        }

        pub fn tune_launch(set_dir: String, max_evals: i64, keys: String, objective: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("set_dir", &set_dir);
            d.put_int("max_evals", max_evals);
            d.put_string("keys", &keys);
            d.put_string("objective", &objective);
            ::flowlang::rustcmd::RustCmd::call("xgrmqk1a09060b7adh10", d).get_object("a")
        }

        pub fn tune_status(set_name: String, tail_lines: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("set_name", &set_name);
            d.put_int("tail_lines", tail_lines);
            ::flowlang::rustcmd::RustCmd::call("iszvis1a090611b01o12", d).get_object("a")
        }

        pub fn sheet(dir: String, photos: String, out: String, cols: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("photos", &photos);
            d.put_string("out", &out);
            d.put_int("cols", cols);
            ::flowlang::rustcmd::RustCmd::call("skqsgr1a0912b51e5i1", d).get_object("a")
        }

        pub fn loopfit(photo: String, photos: String, body_photo: String, out_path: String, rounds: i64, body: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_string("photos", &photos);
            d.put_string("body_photo", &body_photo);
            d.put_string("out_path", &out_path);
            d.put_int("rounds", rounds);
            d.put_boolean("body", body);
            ::flowlang::rustcmd::RustCmd::call("hrpxtr1a096cac46ar1", d).get_object("a")
        }

        pub fn gen_views(trigger: String, lora_path: String, out_dir: String, seed: i64, per_view: i64, basemodel: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("trigger", &trigger);
            d.put_string("lora_path", &lora_path);
            d.put_string("out_dir", &out_dir);
            d.put_int("seed", seed);
            d.put_int("per_view", per_view);
            d.put_string("basemodel", &basemodel);
            ::flowlang::rustcmd::RustCmd::call("nkiqnv1a09d993deer1", d).get_object("a")
        }

        pub fn images_to_mhm(dirs: String, out_path: String, max_extras: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dirs", &dirs);
            d.put_string("out_path", &out_path);
            d.put_int("max_extras", max_extras);
            ::flowlang::rustcmd::RustCmd::call("wzkvsy1a09d994695p1", d).get_object("a")
        }

        pub fn lora_test(trigger: String, lora_path: String, dataset_dirs: String, out_dir: String, seed: i64, per_view: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("trigger", &trigger);
            d.put_string("lora_path", &lora_path);
            d.put_string("dataset_dirs", &dataset_dirs);
            d.put_string("out_dir", &out_dir);
            d.put_int("seed", seed);
            d.put_int("per_view", per_view);
            ::flowlang::rustcmd::RustCmd::call("trhzos1a09d994b8cj1", d).get_object("a")
        }

        pub fn task_generate_views(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("roqvnr1a09ff2d304r1", d).get_object("a")
        }

        pub fn task_images_to_mhm(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ygnpzr1a09ff2d42am1", d).get_object("a")
        }

        pub fn inverse_offset(dirs: String, prefix: String, name: String, note: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dirs", &dirs);
            d.put_string("prefix", &prefix);
            d.put_string("name", &name);
            d.put_string("note", &note);
            ::flowlang::rustcmd::RustCmd::call("wmnnrs1a1cc6540ffs1", d).get_object("a")
        }

        pub fn likeness(mhm: String, refs_dir: String, prefix: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm", &mhm);
            d.put_string("refs_dir", &refs_dir);
            d.put_string("prefix", &prefix);
            ::flowlang::rustcmd::RustCmd::call("kupjnm1a1ccc6d412m1", d).get_object("a")
        }

        pub fn task_fit_local(views_dir: String, out_dir: String, trigger: String, dataset_faces_dir: String, dataset_ref_cache: String, dataset_body_dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("views_dir", &views_dir);
            d.put_string("out_dir", &out_dir);
            d.put_string("trigger", &trigger);
            d.put_string("dataset_faces_dir", &dataset_faces_dir);
            d.put_string("dataset_ref_cache", &dataset_ref_cache);
            d.put_string("dataset_body_dir", &dataset_body_dir);
            ::flowlang::rustcmd::RustCmd::call("nszozn1a1ccc84731h3", d).get_object("a")
        }

        pub fn prod_eval(manifest: String, chars_dir: String, label: String, refit: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("manifest", &manifest);
            d.put_string("chars_dir", &chars_dir);
            d.put_string("label", &label);
            d.put_boolean("refit", refit);
            ::flowlang::rustcmd::RustCmd::call("hgghlk1a1ccd47667l1", d).get_object("a")
        }

        pub fn depth_pass(mhm_path: String, views: String, out_path: String, rounds: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            d.put_string("views", &views);
            d.put_string("out_path", &out_path);
            d.put_int("rounds", rounds);
            ::flowlang::rustcmd::RustCmd::call("wwnpgz1a1cd1b94e5z3", d).get_object("a")
        }

        pub fn test_depth_synthetic(seeds: i64, rounds: i64, size: i64, settings: String, views: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seeds", seeds);
            d.put_int("rounds", rounds);
            d.put_int("size", size);
            d.put_string("settings", &settings);
            d.put_string("views", &views);
            ::flowlang::rustcmd::RustCmd::call("hthiwk1a1cd1c321bh5", d).get_object("a")
        }

        pub fn depth_sensitivity(seed: i64, h: f64, size: i64, yaw: f64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seed", seed);
            d.put_float("h", h);
            d.put_int("size", size);
            d.put_float("yaw", yaw);
            ::flowlang::rustcmd::RustCmd::call("gkjvqm1a1cf9aa1c9n1", d).get_object("a")
        }

        pub fn jaw_sensitivity(seed: i64, h: f64, size: i64, yaws: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seed", seed);
            d.put_float("h", h);
            d.put_int("size", size);
            d.put_string("yaws", &yaws);
            ::flowlang::rustcmd::RustCmd::call("rnzgxx1a1cfa59b6ek1", d).get_object("a")
        }

        pub fn t30_signals(manifest: String, chars_dir: String, out_dir: String, size: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("manifest", &manifest);
            d.put_string("chars_dir", &chars_dir);
            d.put_string("out_dir", &out_dir);
            d.put_int("size", size);
            ::flowlang::rustcmd::RustCmd::call("qwlmhy1a1cfc61f5by1", d).get_object("a")
        }

        pub fn dataset_ref(dir: String, prefix: String, max_images: i64, max_yaw: f64, min_face_px: i64, views: String, views_prefix: String, views_emb: bool, cache_path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("prefix", &prefix);
            d.put_int("max_images", max_images);
            d.put_float("max_yaw", max_yaw);
            d.put_int("min_face_px", min_face_px);
            d.put_string("views", &views);
            d.put_string("views_prefix", &views_prefix);
            d.put_boolean("views_emb", views_emb);
            d.put_string("cache_path", &cache_path);
            ::flowlang::rustcmd::RustCmd::call("wuzmrz1a1d4c34f74q1", d).get_object("a")
        }

        pub fn test_identity_gate() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yxlsmv1a1d4d5e080k7", d).get_object("a")
        }

        pub fn texture_pick(dir: String, prefix: String, max_images: i64, ref_cache: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("prefix", &prefix);
            d.put_int("max_images", max_images);
            d.put_string("ref_cache", &ref_cache);
            ::flowlang::rustcmd::RustCmd::call("vwmils1a1d4e4d013h1", d).get_object("a")
        }

        pub fn body_pick(dir: String, prefix: String, max_images: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("prefix", &prefix);
            d.put_int("max_images", max_images);
            ::flowlang::rustcmd::RustCmd::call("mlmzpk1a1d5244ef2u1", d).get_object("a")
        }

        pub fn dataset_fetch(job: DataObject, want_faces: bool, want_body: bool, cleanup: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_boolean("want_faces", want_faces);
            d.put_boolean("want_body", want_body);
            d.put_boolean("cleanup", cleanup);
            ::flowlang::rustcmd::RustCmd::call("hoiorv1a1d58dc7e7w1", d).get_object("a")
        }

        pub fn task_fit_job_local(job: DataObject, views_dir: String, out_dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            d.put_string("views_dir", &views_dir);
            d.put_string("out_dir", &out_dir);
            ::flowlang::rustcmd::RustCmd::call("itoloj1a1d590c068nc", d).get_object("a")
        }

        pub fn task_pose_control(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xmsswr1a1da69fb80u1", d).get_object("a")
        }

        pub fn pose_eval(manifest: String, out_path: String, label: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("manifest", &manifest);
            d.put_string("out_path", &out_path);
            d.put_string("label", &label);
            ::flowlang::rustcmd::RustCmd::call("uwjvrq1a1da8bf9d8p1", d).get_object("a")
        }

    }
    pub mod assets {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn paths() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rgjoys1a08b4aafb9r1b", d).get_object("a")
        }

        pub fn bootstrap() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rvyxmn1a08b4ae252m1d", d).get_object("a")
        }

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xujgty1a08b4af36fy1f", d).get_object("a")
        }

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zvylql1a09f949a4fj1", d).get_object("a")
        }

    }
    pub mod mh {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn core() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nywpnv1a08b4cc91bh21", d).get_object("a")
        }

        pub fn info() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vmvgqm1a08b4d697et23", d).get_object("a")
        }

        pub fn apply(mhm_path: String, obj_path: String, body_only: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            d.put_string("obj_path", &obj_path);
            d.put_boolean("body_only", body_only);
            ::flowlang::rustcmd::RustCmd::call("uilgqi1a08b4d9721z25", d).get_object("a")
        }

        pub fn selftest() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("zhxhgw1a08b4e0f17h27", d).get_object("a")
        }

        pub fn matrices(rebuild: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_boolean("rebuild", rebuild);
            ::flowlang::rustcmd::RustCmd::call("spqsvl1a08b50ffcfi2f", d).get_object("a")
        }

        pub fn render(mhm_path: String, out_path: String, size: i64, yaw_deg: f64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            d.put_string("out_path", &out_path);
            d.put_int("size", size);
            d.put_float("yaw_deg", yaw_deg);
            ::flowlang::rustcmd::RustCmd::call("wtvpwi1a09020c319p1e", d).get_object("a")
        }

        pub fn parity(mhm_path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            ::flowlang::rustcmd::RustCmd::call("gwpolh1a090240467t24", d).get_object("a")
        }

        pub fn mpfb(mhm_path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            ::flowlang::rustcmd::RustCmd::call("tsorrt1a090247926u26", d).get_object("a")
        }

        pub fn render_aug(mhm_path: String, out_path: String, size: i64, yaw_deg: f64, pitch_deg: f64, light: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            d.put_string("out_path", &out_path);
            d.put_int("size", size);
            d.put_float("yaw_deg", yaw_deg);
            d.put_float("pitch_deg", pitch_deg);
            d.put_string("light", &light);
            ::flowlang::rustcmd::RustCmd::call("krjqri1a097ed2e0ay1", d).get_object("a")
        }

        pub fn project_skin(mhm_path: String, photo: String, size: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            d.put_string("photo", &photo);
            d.put_int("size", size);
            ::flowlang::rustcmd::RustCmd::call("rvnhxi1a09bfadf8ew1", d).get_object("a")
        }

        pub fn export(mhm_path: String, out_dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mhm_path", &mhm_path);
            d.put_string("out_dir", &out_dir);
            ::flowlang::rustcmd::RustCmd::call("kkvkmn1a1d9ef2c2do1", d).get_object("a")
        }

        pub fn export_install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jzmmyi1a1d9f481edx1", d).get_object("a")
        }

        pub fn pose_list() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tuwuim1a1da22794ci1", d).get_object("a")
        }

        pub fn pose_render(char_path: String, pose: String, camera: String, out_dir: String, width: i64, height: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("char_path", &char_path);
            d.put_string("pose", &pose);
            d.put_string("camera", &camera);
            d.put_string("out_dir", &out_dir);
            d.put_int("width", width);
            d.put_int("height", height);
            ::flowlang::rustcmd::RustCmd::call("iprgly1a1da23446cn4", d).get_object("a")
        }

    }
    pub mod face {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn vision(photo: String, debug_dir: String, mirror_tta: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_string("debug_dir", &debug_dir);
            d.put_boolean("mirror_tta", mirror_tta);
            ::flowlang::rustcmd::RustCmd::call("whxwgv1a08b521be0v33", d).get_object("a")
        }

        pub fn pickle(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("ghoyxi1a08b56d834u3a", d).get_object("a")
        }

        pub fn flame(obj_path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("obj_path", &obj_path);
            ::flowlang::rustcmd::RustCmd::call("qqyqot1a08b57ff26i3c", d).get_object("a")
        }

        pub fn wrap(rebuild: bool, dump_dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_boolean("rebuild", rebuild);
            d.put_string("dump_dir", &dump_dir);
            ::flowlang::rustcmd::RustCmd::call("ivloqj1a08b719aaep4", d).get_object("a")
        }

        pub fn appearance(photo: String, gender: f64, age: f64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_float("gender", gender);
            d.put_float("age", age);
            ::flowlang::rustcmd::RustCmd::call("nlxzss1a08b862e7bw10", d).get_object("a")
        }

        pub fn twin(photo: String, out: String, crop: f64, scale: f64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_string("out", &out);
            d.put_float("crop", crop);
            d.put_float("scale", scale);
            ::flowlang::rustcmd::RustCmd::call("prwyin1a08b87378cp17", d).get_object("a")
        }

        pub fn onnx_info(path: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("vwiznr1a0901a2872q10", d).get_object("a")
        }

        pub fn identity(photo: String, other: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_string("other", &other);
            ::flowlang::rustcmd::RustCmd::call("qsnnms1a0902194c2p20", d).get_object("a")
        }

        pub fn dataset(subjects: i64, out_dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("subjects", subjects);
            d.put_string("out_dir", &out_dir);
            ::flowlang::rustcmd::RustCmd::call("qovxqk1a090225b36u22", d).get_object("a")
        }

        pub fn landmarks(photo: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            ::flowlang::rustcmd::RustCmd::call("spyigu1a094f26640k1", d).get_object("a")
        }

        pub fn vl(photo: String, force: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_boolean("force", force);
            ::flowlang::rustcmd::RustCmd::call("pxjmru1a095b0b067j1", d).get_object("a")
        }

        pub fn pose(photo: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            ::flowlang::rustcmd::RustCmd::call("xnlgsy1a096c88cb4n1", d).get_object("a")
        }

        pub fn matte(photo: String, render_bg: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            d.put_string("render_bg", &render_bg);
            ::flowlang::rustcmd::RustCmd::call("lzoxlg1a09704c857o1", d).get_object("a")
        }

        pub fn headpose(photo: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("photo", &photo);
            ::flowlang::rustcmd::RustCmd::call("jxwxrj1a09b05303bq1", d).get_object("a")
        }

        pub fn contour(image: String, side: i64, other: String, debug_png: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("image", &image);
            d.put_int("side", side);
            d.put_string("other", &other);
            d.put_string("debug_png", &debug_png);
            ::flowlang::rustcmd::RustCmd::call("qlrslm1a1cd1a9e13i1", d).get_object("a")
        }

    }
    pub mod solve {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn fista() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uxmgpp1a08b5182dbo31", d).get_object("a")
        }

        pub fn synthetic(seed: i64, active: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seed", seed);
            d.put_int("active", active);
            ::flowlang::rustcmd::RustCmd::call("omhomn1a08b53c516p35", d).get_object("a")
        }

        pub fn fit(seed: i64, active: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("seed", seed);
            d.put_int("active", active);
            ::flowlang::rustcmd::RustCmd::call("wjlrvu1a08b786ebfv6", d).get_object("a")
        }

    }
}

pub mod minifig {
    pub mod minifig {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn check_for_job(uuid: String, tasks: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_array("tasks", tasks);
            ::flowlang::rustcmd::RustCmd::call("yonzix194ed099f12z26", d).get_object("a")
        }

        pub fn composite_job(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ryrppr19533f642c7t811", d).get_object("a")
        }

        pub fn download_from_store(store_id: String, file_path: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("store_id", &store_id);
            d.put_string("file_path", &file_path);
            ::flowlang::rustcmd::RustCmd::call("oujtox19605fdf4eco1b6", d).get_boolean("a")
        }

        pub fn get_stats() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tkrvjo19a9cee338fr32", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("gksnol18d84cb94f4ke8", d).get_object("a")
        }

        pub fn job(data: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("data", data);
            ::flowlang::rustcmd::RustCmd::call("pzpwxo18d864e7315x53", d).get_object("a")
        }

        pub fn unlock() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uzmitt18d84f6871ah14b", d).get_object("a")
        }

        pub fn upload_to_store(file_path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("file_path", &file_path);
            ::flowlang::rustcmd::RustCmd::call("nrqgls19605e79a8bq182", d).get_string("a")
        }

        pub fn set_polling(polling: bool) -> String {
            let mut d = DataObject::new();
            d.put_boolean("polling", polling);
            ::flowlang::rustcmd::RustCmd::call("yvpgzh19e756a8c45q14e1", d).get_string("a")
        }

        pub fn get_setup() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ghpihl1a1e0321e2ao1", d).get_object("a")
        }

        pub fn set_setup(setup: DataObject, dry_run: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("setup", setup);
            d.put_boolean("dry_run", dry_run);
            ::flowlang::rustcmd::RustCmd::call("nvkqgm1a1e03eea69x1", d).get_object("a")
        }

        pub fn test_setup(live: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_boolean("live", live);
            ::flowlang::rustcmd::RustCmd::call("plhjzk1a1e0476242q1", d).get_object("a")
        }

    }
}

pub mod nebula {
    pub mod lighthouse {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod nebula {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn add_member(servicename: String, peer: String, ipaddress: String, groups: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_string("peer", &peer);
            d.put_string("ipaddress", &ipaddress);
            d.put_string("groups", &groups);
            ::flowlang::rustcmd::RustCmd::call("sisygw184fc3f0cffp14", d).get_object("a")
        }

        pub fn build_config(servicename: String) -> String {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("ynjosj184fc757ea6g8c", d).get_string("a")
        }

        pub fn create_network(name: String, subnet: String, port: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("subnet", &subnet);
            d.put_string("port", &port);
            ::flowlang::rustcmd::RustCmd::call("srmvjz184fc93489dscf", d).get_object("a")
        }

        pub fn info() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vonhpn184fcbcae11r12c", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rvhgkr190c3084286y3de", d).get_object("a")
        }

        pub fn install_release(url: String, version: String) -> String {
            let mut d = DataObject::new();
            d.put_string("url", &url);
            d.put_string("version", &version);
            ::flowlang::rustcmd::RustCmd::call("ujwsot184fcf29e32j1a2", d).get_string("a")
        }

        pub fn install_service(servicename: String) -> String {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("lgnhmm184fe27c57dt3", d).get_string("a")
        }

        pub fn join_network(servicename: String, subnet: String, ipaddress: String, port: String, owner: String, ca_crt: String, host_crt: String, host_key: String, lighthouses: DataObject, groups: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_string("subnet", &subnet);
            d.put_string("ipaddress", &ipaddress);
            d.put_string("port", &port);
            d.put_string("owner", &owner);
            d.put_string("ca_crt", &ca_crt);
            d.put_string("host_crt", &host_crt);
            d.put_string("host_key", &host_key);
            d.put_object("lighthouses", lighthouses);
            d.put_string("groups", &groups);
            ::flowlang::rustcmd::RustCmd::call("omjmup184fe38c98ej2a", d).get_object("a")
        }

        pub fn members(servicename: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("jymqyq184fe430846i41", d).get_object("a")
        }

        pub fn restart_service(servicename: String) -> String {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("jvqmnp184fe4a3043p52", d).get_string("a")
        }

        pub fn save_config(servicename: String, config: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_object("config", config);
            ::flowlang::rustcmd::RustCmd::call("qznznz184fca6baaclfb", d).get_object("a")
        }

        pub fn start(servicename: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("hpsujs190c1e02ff6o143", d).get_object("a")
        }

        pub fn start_service(servicename: String) -> String {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("mppkug184fe8f5a97rea", d).get_string("a")
        }

        pub fn stop_service(servicename: String) -> String {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("jqlvpv184fe9036e4ked", d).get_string("a")
        }

        pub fn uninstall_service(servicename: String) -> String {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("pvwytp1855e18b651y18", d).get_string("a")
        }

        pub fn remove_member(servicename: String, peer: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_string("peer", &peer);
            ::flowlang::rustcmd::RustCmd::call("lnrqmk19ff0944578v1", d).get_object("a")
        }

        pub fn stop(servicename: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            ::flowlang::rustcmd::RustCmd::call("kzitxo1a03e29c32bk1", d).get_object("a")
        }

        pub fn set_boot(servicename: String, enabled: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_boolean("enabled", enabled);
            ::flowlang::rustcmd::RustCmd::call("riwrxj1a03e2afc73o1", d).get_object("a")
        }

        pub fn releases() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ugmpxx1a03e2b03e0p1", d).get_object("a")
        }

        pub fn endpoints(servicename: String, observe: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_string("observe", &observe);
            ::flowlang::rustcmd::RustCmd::call("gnnlzm1a03e2ba6c8y1", d).get_object("a")
        }

        pub fn update_hosts(servicename: String, hosts: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_object("hosts", hosts);
            ::flowlang::rustcmd::RustCmd::call("rrpqpp1a03e2baf27y1", d).get_object("a")
        }

        pub fn port_status(port: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("port", &port);
            ::flowlang::rustcmd::RustCmd::call("ouiwvt1a212cf9227z1", d).get_object("a")
        }

        pub fn add_phone(servicename: String, device_name: String, groups: String, pubkey: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_string("device_name", &device_name);
            d.put_string("groups", &groups);
            d.put_string("pubkey", &pubkey);
            ::flowlang::rustcmd::RustCmd::call("qrxkvt1a2138dd957y1", d).get_object("a")
        }

        pub fn update_blocklist(servicename: String, blocklist: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_object("blocklist", blocklist);
            ::flowlang::rustcmd::RustCmd::call("lzziyn1a213f02582h1", d).get_object("a")
        }

        pub fn set_firewall(servicename: String, mode: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("servicename", &servicename);
            d.put_string("mode", &mode);
            ::flowlang::rustcmd::RustCmd::call("pmwpky1a213f029b0x1", d).get_object("a")
        }

    }
    pub mod network {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod member {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod nio {
    pub mod api {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod architecture {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod commands {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod commandspython {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod commandsrust {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod controls {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod core_app {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod core_dev {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod core_peer {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod diagram_architecture {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod doc {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod filesystem {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowlang {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod helloworld {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod installation {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod introduction {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod ndata {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod nio {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod nosql {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod services {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod core_security {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod peer {
    pub mod headsup {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod peer {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn discovery() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mlrhvx183e6eabd19xb4", d).get_object("a")
        }

        pub fn info(nn_sessionid: String, uuid: Data, salt: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            d.set_property("uuid", uuid);
            d.set_property("salt", salt);
            ::flowlang::rustcmd::RustCmd::call("tkwkml18390d46728m8", d).get_object("a")
        }

        pub fn local(request: DataObject, nn_session: DataObject, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("request", request);
            d.put_object("nn_session", nn_session);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("nylhvq183f6b61e43oc2", d).get_object("a")
        }

        pub fn peers() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ywokvt1838c110d92l8", d).get_array("a")
        }

        pub fn remote(nn_path: String, nn_params: DataObject, nn_headers: DataObject) -> DataBytes {
            let mut d = DataObject::new();
            d.put_string("nn_path", &nn_path);
            d.put_object("nn_params", nn_params);
            d.put_object("nn_headers", nn_headers);
            ::flowlang::rustcmd::RustCmd::call("txnvil183f6ffdf58w1d", d).get_bytes("a")
        }

        pub fn peer_key(uuid: String, action: String, publickey: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("action", &action);
            d.put_string("publickey", &publickey);
            ::flowlang::rustcmd::RustCmd::call("xsjxyj1a1f8e3c8bej1", d).get_object("a")
        }

        pub fn connect_back(addresses: DataArray, port: i64, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("addresses", addresses);
            d.put_int("port", port);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("ihhmto1a23bf18a31j3f", d).get_object("a")
        }

        pub fn watch_links() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("shxjgz1a27ecd63dfr1", d).get_string("a")
        }

        pub fn public_address(refresh: Data) -> DataObject {
            let mut d = DataObject::new();
            d.set_property("refresh", refresh);
            ::flowlang::rustcmd::RustCmd::call("sqhhvg1a280005411o1", d).get_object("a")
        }

        pub fn connect(uuid: String, targets: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.set_property("targets", targets);
            ::flowlang::rustcmd::RustCmd::call("rtwygl1a280045792z1", d).get_object("a")
        }

    }
    pub mod peer_model {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod reboot {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hygrki1842eac55a9w2a", d).get_object("a")
        }

        pub fn reboot() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jmhvzv1843439faa0i305", d).get_object("a")
        }

    }
    pub mod service {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn close_stream(uuid: String, streamid: i64, write: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_int("streamid", streamid);
            d.put_boolean("write", write);
            ::flowlang::rustcmd::RustCmd::call("zqxtsm18d3d4ef2b3j101", d).get_object("a")
        }

        pub fn discovery() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vtxmqr183e5ff3ef5u82", d).get_string("a")
        }

        pub fn exec(uuid: String, app: String, cmd: String, params: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("app", &app);
            d.put_string("cmd", &cmd);
            d.put_object("params", params);
            ::flowlang::rustcmd::RustCmd::call("nmojwg18386b2f0d2n2", d).get_object("a")
        }

        pub fn get_stream(uuid: String, stream_id: i64) -> DataBytes {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_int("stream_id", stream_id);
            ::flowlang::rustcmd::RustCmd::call("hlmugl188ab38379arb5", d).get_bytes("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("grvupm18379e9a159n8", d).get_object("a")
        }

        pub fn listen(ipaddr: String, port: i64) -> i64 {
            let mut d = DataObject::new();
            d.put_string("ipaddr", &ipaddr);
            d.put_int("port", port);
            ::flowlang::rustcmd::RustCmd::call("irxuhn18379cef5bcp4", d).get_int("a")
        }

        pub fn listen_udp(ipaddr: String, port: i64) -> i64 {
            let mut d = DataObject::new();
            d.put_string("ipaddr", &ipaddr);
            d.put_int("port", port);
            ::flowlang::rustcmd::RustCmd::call("rgxowg183ad6b7a12u6", d).get_int("a")
        }

        pub fn maintenance() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rjntml18385b15b5ch0", d).get_string("a")
        }

        pub fn new_stream(uuid: String) -> i64 {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            ::flowlang::rustcmd::RustCmd::call("myuvuz18d36f76d2cg3", d).get_int("a")
        }

        pub fn session_expire(user: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("user", user);
            ::flowlang::rustcmd::RustCmd::call("lvvzvn183bd066566j4", d).get_object("a")
        }

        pub fn stream_write(uuid: String, stream_id: i64, data: DataBytes) -> bool {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_int("stream_id", stream_id);
            d.put_bytes("data", data);
            ::flowlang::rustcmd::RustCmd::call("pmumpq18d39a2594cp3", d).get_boolean("a")
        }

        pub fn tcp_connect(uuid: String, ipaddr: String, port: i64) -> bool {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("ipaddr", &ipaddr);
            d.put_int("port", port);
            ::flowlang::rustcmd::RustCmd::call("ltnpiq18385ba6cc7u3", d).get_boolean("a")
        }

        pub fn udp_connect(ipaddr: String, port: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("ipaddr", &ipaddr);
            d.put_int("port", port);
            ::flowlang::rustcmd::RustCmd::call("gloivk183adf03115od", d).get_object("a")
        }

        pub fn connection_status(uuid: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            ::flowlang::rustcmd::RustCmd::call("kvvslq1a23895946fp9b", d).get_array("a")
        }

        pub fn exec_via(uuid: String, mode: String, app: String, cmd: String, params: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("mode", &mode);
            d.put_string("app", &app);
            d.put_string("cmd", &cmd);
            d.put_object("params", params);
            ::flowlang::rustcmd::RustCmd::call("ymihwq1a2389e7eb0s29", d).get_object("a")
        }

    }
    pub mod peer_select {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod peerchat {
    pub mod peerchat {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn flush(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("gqwrkg1a1c7084cb7p2", d).get_string("a")
        }

        pub fn receive(id: String, text: String, time: i64, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("text", &text);
            d.put_int("time", time);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("plnkpl1a1c708dbf1h4", d).get_string("a")
        }

        pub fn send(peer: String, text: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("text", &text);
            ::flowlang::rustcmd::RustCmd::call("syywuz1a1c7090a2ei6", d).get_object("a")
        }

        pub fn history(peer: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            ::flowlang::rustcmd::RustCmd::call("uwunjk1a1c70914dei8", d).get_array("a")
        }

        pub fn chats() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wtmxyk1a1c70922c1xa", d).get_array("a")
        }

        pub fn chat_settings(peer: String, settings: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_object("settings", settings);
            ::flowlang::rustcmd::RustCmd::call("szvpth1a2814a2d4ahb", d).get_object("a")
        }

        pub fn search(query: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("query", &query);
            ::flowlang::rustcmd::RustCmd::call("qkmpqj1a2814a2fdfzf", d).get_array("a")
        }

        pub fn export(peer: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            ::flowlang::rustcmd::RustCmd::call("tskkor1a2814a3281n13", d).get_array("a")
        }

        pub fn version() -> i64 {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jxvhsx1a281548df7p16", d).get_int("a")
        }

        pub fn inbox(id: String, item: DataObject, nn_session: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_object("item", item);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("nwujnh1a28154913ak1a", d).get_string("a")
        }

        pub fn post(peer: String, text: String, ents: DataArray, reply: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("text", &text);
            d.put_array("ents", ents);
            d.put_string("reply", &reply);
            ::flowlang::rustcmd::RustCmd::call("onumlr1a28154947ey1e", d).get_object("a")
        }

        pub fn edit(peer: String, id: String, text: String, ents: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("id", &id);
            d.put_string("text", &text);
            d.put_array("ents", ents);
            ::flowlang::rustcmd::RustCmd::call("jtilmp1a2815497cfr22", d).get_object("a")
        }

        pub fn delete(peer: String, ids: DataArray, everyone: bool) -> i64 {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_array("ids", ids);
            d.put_boolean("everyone", everyone);
            ::flowlang::rustcmd::RustCmd::call("kgxjqj1a281549b22k26", d).get_int("a")
        }

        pub fn react(peer: String, id: String, emoji: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("id", &id);
            d.put_string("emoji", &emoji);
            ::flowlang::rustcmd::RustCmd::call("qiwqlu1a281549e77i2a", d).get_object("a")
        }

        pub fn upload(uid: String, offset: i64, chunk: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uid", &uid);
            d.put_int("offset", offset);
            d.put_string("chunk", &chunk);
            ::flowlang::rustcmd::RustCmd::call("zjrmwk1a2815df0f8nf", d).get_object("a")
        }

        pub fn attach(peer: String, uid: String, file: DataObject, text: String, ents: DataArray, reply: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("uid", &uid);
            d.put_object("file", file);
            d.put_string("text", &text);
            d.put_array("ents", ents);
            d.put_string("reply", &reply);
            ::flowlang::rustcmd::RustCmd::call("nozhvi1a2815df550z13", d).get_object("a")
        }

        pub fn pull(fid: String, nn_session: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("fid", &fid);
            d.put_object("nn_session", nn_session);
            ::flowlang::rustcmd::RustCmd::call("wqqrtw1a2815df9b3p17", d).get_object("a")
        }

        pub fn fetch(peer: String, id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("rniumm1a2815dfe12x1b", d).get_string("a")
        }

        pub fn transfers() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("olhwxm1a2815e027dl1f", d).get_array("a")
        }

        pub fn media(peer: String, fid: String, dl: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("fid", &fid);
            d.put_string("dl", &dl);
            ::flowlang::rustcmd::RustCmd::call("nwzzvr1a2815e06f0g23", d).get_object("a")
        }

        pub fn unfile(peer: String, id: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("qrwssv1a2815e0b6cj27", d).get_object("a")
        }

        pub fn export_zip(peer: String, tz: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_int("tz", tz);
            ::flowlang::rustcmd::RustCmd::call("nkquii1a2815e0feeu2b", d).get_object("a")
        }

        pub fn export_file(peer: String, name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("vlnyuh1a2815e147cz2f", d).get_object("a")
        }

        pub fn bg_photo(peer: String, uid: String, from: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("uid", &uid);
            d.put_string("from", &from);
            ::flowlang::rustcmd::RustCmd::call("wpzkxp1a2815e1926g33", d).get_object("a")
        }

        pub fn bg(peer: String, v: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("v", &v);
            ::flowlang::rustcmd::RustCmd::call("quvkuj1a2815e1dd4q37", d).get_object("a")
        }

        pub fn set_ttl(peer: String, ttl: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_int("ttl", ttl);
            ::flowlang::rustcmd::RustCmd::call("qqslvs1a28167ba9dg3e", d).get_object("a")
        }

        pub fn clear(peer: String, everyone: bool) -> String {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_boolean("everyone", everyone);
            ::flowlang::rustcmd::RustCmd::call("yywpxu1a28167bf92q42", d).get_string("a")
        }

        pub fn sweep() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mwmsyr1a2816987e7t8", d).get_string("a")
        }

        pub fn sticker_add(uid: String, mime: String, w: i64, h: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("uid", &uid);
            d.put_string("mime", &mime);
            d.put_int("w", w);
            d.put_int("h", h);
            ::flowlang::rustcmd::RustCmd::call("xninlg1a2817d7374k5", d).get_object("a")
        }

        pub fn stickers() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rzmmgs1a2817d8e43pa", d).get_array("a")
        }

        pub fn sticker_remove(sid: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("sid", &sid);
            ::flowlang::rustcmd::RustCmd::call("ymqrjn1a2817d935cye", d).get_boolean("a")
        }

        pub fn sticker(sid: String, v: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("sid", &sid);
            d.put_string("v", &v);
            ::flowlang::rustcmd::RustCmd::call("pmiquz1a2817d9857t12", d).get_object("a")
        }

        pub fn send_sticker(peer: String, sid: String, reply: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("peer", &peer);
            d.put_string("sid", &sid);
            d.put_string("reply", &reply);
            ::flowlang::rustcmd::RustCmd::call("mxlkwq1a2817d9d66h16", d).get_object("a")
        }

    }
}

pub mod powerwall {
    pub mod powerwall {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn status() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("srhtlx1a1d4ec93fdr2", d).get_object("a")
        }

        pub fn connect() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wvvmin1a1daed9df4g1", d).get_object("a")
        }

    }
}

pub mod raspberry {
    pub mod cpu {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod disk {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod memory {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod raspberry {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn arch() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ikjksv18728f0ca40q63", d).get_string("a")
        }

        pub fn cpu() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nmrzsl18513568ccdo331", d).get_object("a")
        }

        pub fn device() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("iyznpq18513530ee2w327", d).get_string("a")
        }

        pub fn disks() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("uzxrlj185135ce2c5i345", d).get_array("a")
        }

        pub fn info() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("yrqktu18508da0c72g11", d).get_object("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("khxgvv18530b685b7v2c9", d).get_object("a")
        }

        pub fn memory() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kzkpvj185135b4174z33e", d).get_object("a")
        }

        pub fn os() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xijrwh18728e08d92l3d5", d).get_object("a")
        }

        pub fn temp() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wkyqzm185135eb268m34c", d).get_object("a")
        }

    }
    pub mod temperature {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod apt {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_available() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kpturq185d21bef9dt22", d).get_object("a")
        }

        pub fn update() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("svstyl185d210ffb7g9d6", d).get_object("a")
        }

        pub fn upgrade() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pjjmwh185d21e032bu2f", d).get_object("a")
        }

    }
}

pub mod runtime {
}

pub mod scratch {
    pub mod build_docker_image {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn build_master_source(build_dir: String, overlay_dir: String, src_data_dir: String, libraries: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("build_dir", &build_dir);
            d.put_string("overlay_dir", &overlay_dir);
            d.put_string("src_data_dir", &src_data_dir);
            d.put_array("libraries", libraries);
            ::flowlang::rustcmd::RustCmd::call("jluxhy198801fe88ep9d6", d).get_object("a")
        }

    }
    pub mod chat {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn ask_llm(prompt: String, system_prompt: Data) -> String {
            let mut d = DataObject::new();
            d.put_string("prompt", &prompt);
            d.set_property("system_prompt", system_prompt);
            ::flowlang::rustcmd::RustCmd::call("ukrzqp1988a68aff7g256", d).get_string("a")
        }

        pub fn chat(message: String, context: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("message", &message);
            d.put_object("context", context);
            ::flowlang::rustcmd::RustCmd::call("xttrkn1975b7ab76dg2a1", d).get_string("a")
        }

        pub fn describe_command(lib: String, ctl: String, cmd: String) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            ::flowlang::rustcmd::RustCmd::call("skzupu19867c87171mb19", d).get_string("a")
        }

        pub fn list_tools() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sqrymt197c1a51b75t50", d).get_object("a")
        }

    }
    pub mod command_metadata {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn describe_command(command_name: String, lang: String, returntype: String, groups: String, params: DataArray, imports: String, code: String, current_description: String) -> String {
            let mut d = DataObject::new();
            d.put_string("command_name", &command_name);
            d.put_string("lang", &lang);
            d.put_string("returntype", &returntype);
            d.put_string("groups", &groups);
            d.put_array("params", params);
            d.put_string("imports", &imports);
            d.put_string("code", &code);
            d.put_string("current_description", &current_description);
            ::flowlang::rustcmd::RustCmd::call("qipmpn19867c0aa2fwb07", d).get_string("a")
        }

        pub fn describe_parameter(command_name: String, param_name: String, param_type: String, current_param_description: String, lang: String, returntype: String, groups: String, all_command_params: DataArray, imports: String, code: String) -> String {
            let mut d = DataObject::new();
            d.put_string("command_name", &command_name);
            d.put_string("param_name", &param_name);
            d.put_string("param_type", &param_type);
            d.put_string("current_param_description", &current_param_description);
            d.put_string("lang", &lang);
            d.put_string("returntype", &returntype);
            d.put_string("groups", &groups);
            d.put_array("all_command_params", all_command_params);
            d.put_string("imports", &imports);
            d.put_string("code", &code);
            ::flowlang::rustcmd::RustCmd::call("whthou1986856b99fs12c", d).get_string("a")
        }

    }
    pub mod confirm {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod detect_nix {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn detect_nix() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("kjnxqr1987082b8b0u1c", d).get_object("a")
        }

        pub fn system_call(args: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("args", args);
            ::flowlang::rustcmd::RustCmd::call("zhlvpw198707807b3o14", d).get_object("a")
        }

    }
    pub mod helloworld {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod map {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn gpx_aggregator(directory_path: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("directory_path", &directory_path);
            ::flowlang::rustcmd::RustCmd::call("xhtlps197beb58342t68", d).get_array("a")
        }

        pub fn trails(points_array: DataArray) -> DataArray {
            let mut d = DataObject::new();
            d.put_array("points_array", points_array);
            ::flowlang::rustcmd::RustCmd::call("pwojuu197be773e8au20", d).get_array("a")
        }

    }
    pub mod nix_config_editor {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn save_nix_config(file_path: String, new_content: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("file_path", &file_path);
            d.put_string("new_content", &new_content);
            ::flowlang::rustcmd::RustCmd::call("rjptsi1988c5a5129y124", d).get_object("a")
        }

    }
    pub mod pystuff {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod scratch {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn do_the_thing() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rvijkr1975aa659achc6", d).get_object("a")
        }

        pub fn gen_flux() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("svyvwr1978ed45bf9r18", d).get_object("a")
        }

        pub fn genwen() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qxwqgn197519d9ecdl19", d).get_string("a")
        }

        pub fn load_candle_twice() -> bool {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("osypuz19773657d57k24", d).get_boolean("a")
        }

        pub fn log_http_begin(timestamp: i64, referer: String) -> String {
            let mut d = DataObject::new();
            d.put_int("timestamp", timestamp);
            d.put_string("referer", &referer);
            ::flowlang::rustcmd::RustCmd::call("lhhxyl1989e5d306bn10a", d).get_string("a")
        }

        pub fn loradude_versions() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("jlluov197467314b3o191", d).get_array("a")
        }

        pub fn prune_filevergnugen() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vnzhxl198f66e329fn72a", d).get_object("a")
        }

        pub fn find_broken_files(dir1: String, dir2: String) -> DataArray {
            let mut d = DataObject::new();
            d.put_string("dir1", &dir1);
            d.put_string("dir2", &dir2);
            ::flowlang::rustcmd::RustCmd::call("jlvljg19f84c1bec2rb6f", d).get_array("a")
        }

    }
    pub mod stripe {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn fetch_data() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ipwnig1984cf3a3d9o24e6", d).get_array("a")
        }

    }
    pub mod users {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn list_users() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("suxpzq19b8e4d3892r636", d).get_array("a")
        }

    }
    pub mod skills {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn plan_decomposition_progress() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sivsol1a15e9cc3e9k322b", d).get_object("a")
        }

        pub fn chrome_eval(js: String, timeout_ms: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("js", &js);
            d.put_int("timeout_ms", timeout_ms);
            ::flowlang::rustcmd::RustCmd::call("oyzilg1a15f8b368ax45e", d).get_object("a")
        }

        pub fn qwenvl_captions_selftest(mode: String, confirm: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mode", &mode);
            d.put_string("confirm", &confirm);
            ::flowlang::rustcmd::RustCmd::call("wtsyuv1a168582cd8q1851", d).get_object("a")
        }

        pub fn run_bg(lib: String, ctl: String, cmd: String, args: DataObject, name: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            d.put_string("name", &name);
            ::flowlang::rustcmd::RustCmd::call("lpqjgs1a1687d52fao56", d).get_object("a")
        }

        pub fn wan22_e2e(mode: String, jobid: String, trigger: String, store_captions: String, confirm: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("mode", &mode);
            d.put_string("jobid", &jobid);
            d.put_string("trigger", &trigger);
            d.put_string("store_captions", &store_captions);
            d.put_string("confirm", &confirm);
            ::flowlang::rustcmd::RustCmd::call("nzimgn1a1688a12faob2", d).get_object("a")
        }

        pub fn qweni_captions_selftest() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rxhzlr1a168b4833au19f", d).get_object("a")
        }

        pub fn qweni_store_roundtrip(source_store: String, trigger: String, keep: bool) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("source_store", &source_store);
            d.put_string("trigger", &trigger);
            d.put_boolean("keep", keep);
            ::flowlang::rustcmd::RustCmd::call("qqsmrv1a168ccbf42t28b", d).get_object("a")
        }

        pub fn flowstep_p0_rust_callee(a: String) -> String {
            let mut d = DataObject::new();
            d.put_string("a", &a);
            ::flowlang::rustcmd::RustCmd::call("rrxrqz1a169ec86cal11f", d).get_string("a")
        }

        pub fn flowstep_p3_check(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("yuloqu1a16a4215a9g80", d).get_object("a")
        }

        pub fn facet_view(lib: String, ctl: String, facet: String, query: String, from: i64, to: i64) -> String {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("facet", &facet);
            d.put_string("query", &query);
            d.put_int("from", from);
            d.put_int("to", to);
            ::flowlang::rustcmd::RustCmd::call("ltkmsn1a16a6520c5z146", d).get_string("a")
        }

        pub fn board_watch(claim_contains: String, expect_lifecycle: String, parent_contains: String, timeout_ms: i64, interval_ms: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("claim_contains", &claim_contains);
            d.put_string("expect_lifecycle", &expect_lifecycle);
            d.put_string("parent_contains", &parent_contains);
            d.put_int("timeout_ms", timeout_ms);
            d.put_int("interval_ms", interval_ms);
            ::flowlang::rustcmd::RustCmd::call("phzlws1a16e62662aq3a", d).get_object("a")
        }

        pub fn grep_rust(lib: String, ctl: String, cmd: String, query: String, from: i64, to: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_string("query", &query);
            d.put_int("from", from);
            d.put_int("to", to);
            ::flowlang::rustcmd::RustCmd::call("shjmwg1a16e680162k48", d).get_object("a")
        }

        pub fn board_state() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hnnggv1a16e6a3c7dn4f", d).get_object("a")
        }

        pub fn flowstep_r3_mutate(o: DataObject, k: String, v: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("o", o);
            d.put_string("k", &k);
            d.put_string("v", &v);
            ::flowlang::rustcmd::RustCmd::call("wknhul1a17024b93bn264", d).get_object("a")
        }

        pub fn flowstep_r3_alias_probe() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ktjlzv1a1702a263br277", d).get_object("a")
        }

        pub fn flowstep_r3_persistent_probe(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("islnzw1a170702e2ci187", d).get_object("a")
        }

        pub fn flowstep_r3_branch_probe(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("swqjhk1a172d3a65ei5c", d).get_object("a")
        }

        pub fn flowstep_r3_fork_everywhere(home: String, only: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            d.put_string("only", &only);
            ::flowlang::rustcmd::RustCmd::call("rlmyqy1a1733b1bc5n5d", d).get_object("a")
        }

        pub fn flowstep_r3_trim(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("khvpjp1a17342f1b9h94", d).get_object("a")
        }

        pub fn flowstep_r3_pjoin_check(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("ziprzi1a17362d4e9s80", d).get_object("a")
        }

        pub fn flowstep_r3_split_check(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("pwghnz1a191b99d09ua15", d).get_object("a")
        }

        pub fn flowstep_r3_seq_check(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("pkntom1a191d3af12ob3", d).get_object("a")
        }

        pub fn flowstep_r4_gate(name: String, i: i64) -> String {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_int("i", i);
            ::flowlang::rustcmd::RustCmd::call("koykjx1a191f4d8a6tca", d).get_string("a")
        }

        pub fn flowstep_r4_check(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("xglihn1a191f8f672le3", d).get_object("a")
        }

        pub fn flowstep_r6_default_check(home: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("home", &home);
            ::flowlang::rustcmd::RustCmd::call("xjxxhi1a1926b9050v1fe", d).get_object("a")
        }

        pub fn r6_gl_pixdiff(name: String, against: String, x: i64, y: i64, w: i64, h: i64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("name", &name);
            d.put_string("against", &against);
            d.put_int("x", x);
            d.put_int("y", y);
            d.put_int("w", w);
            d.put_int("h", h);
            ::flowlang::rustcmd::RustCmd::call("hqujot1a192a27ceav159", d).get_object("a")
        }

        pub fn committer_test_llm(messages: DataArray, tools: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_array("messages", messages);
            d.put_array("tools", tools);
            ::flowlang::rustcmd::RustCmd::call("lqhwky1a1c629e050ldd", d).get_object("a")
        }

    }
    pub mod stageclock {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod behavpeer_model {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod comp_peer {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod comp_app {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod plan_autonomy_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flow3d_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod wan22_caption_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod qweni_caption_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod synchro_s3_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_p0_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn progress() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qhqiuw1a16eb0ab0ck197", d).get_object("a")
        }

    }
    pub mod flowstep_p1_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_p2_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_p3_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_p4_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_p5_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_r2_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn debug_step(session: String, mode: String, pick: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            d.put_string("mode", &mode);
            d.put_object("pick", pick);
            ::flowlang::rustcmd::RustCmd::call("ypgjvs1a1701e59b5q250", d).get_object("a")
        }

        pub fn debug_start(lib: String, ctl: String, cmd: String, body: DataObject, args: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("body", body);
            d.put_object("args", args);
            ::flowlang::rustcmd::RustCmd::call("tortlg1a1701e5f6fy252", d).get_object("a")
        }

        pub fn debug_state(session: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            ::flowlang::rustcmd::RustCmd::call("xtmiru1a1701e651am254", d).get_object("a")
        }

        pub fn debug_stop(session: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("session", &session);
            ::flowlang::rustcmd::RustCmd::call("xvxvyh1a170427181r86", d).get_object("a")
        }

        pub fn debug_reap() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("iigvyz1a191f4638frc7", d).get_object("a")
        }

        pub fn run_flow(lib: String, ctl: String, cmd: String, args: DataObject, events: i64, budget: i64, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lib", &lib);
            d.put_string("ctl", &ctl);
            d.put_string("cmd", &cmd);
            d.put_object("args", args);
            d.put_int("events", events);
            d.put_int("budget", budget);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("jrmqgt1a192164d7eyb0", d).get_object("a")
        }

    }
    pub mod flowstep_r3_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod moss_image_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_r4_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_r5_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod flowstep_r6_progress {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod security {
    pub mod security {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn current_user(nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("ihxsxh18410251dfapf7", d).get_object("a")
        }

        pub fn deleteuser(id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            ::flowlang::rustcmd::RustCmd::call("jszjgy1836bfe023ckc", d).get_string("a")
        }

        pub fn groups() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("qjmvtm1836b1bc850o9", d).get_array("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("suvlkp1846cfa2235q2c", d).get_object("a")
        }

        pub fn setuser(id: String, displayname: String, password: String, groups: DataArray, keepalive: Data, address: Data, port: Data) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("id", &id);
            d.put_string("displayname", &displayname);
            d.put_string("password", &password);
            d.put_array("groups", groups);
            d.set_property("keepalive", keepalive);
            d.set_property("address", address);
            d.set_property("port", port);
            ::flowlang::rustcmd::RustCmd::call("soqxoo1836bb51d5dy2", d).get_object("a")
        }

        pub fn users() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("ysnihn1836b0814aen5", d).get_object("a")
        }

    }
}

pub mod site {
    pub mod blog {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod contact {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn contact(msg: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("msg", msg);
            ::flowlang::rustcmd::RustCmd::call("lulggq1870acd1845l37c", d).get_string("a")
        }

    }
    pub mod definition {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod footer {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod services {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod site {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod software {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod store {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod terms {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod topnav {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
    pub mod privacy {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

    }
}

pub mod storage {
    pub mod storage {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn authorize_download(pub_key: String, store_id: String) -> String {
            let mut d = DataObject::new();
            d.put_string("pub_key", &pub_key);
            d.put_string("store_id", &store_id);
            ::flowlang::rustcmd::RustCmd::call("tptwvn195fcccd48ez320", d).get_string("a")
        }

        pub fn authorize_upload(pub_key: String) -> String {
            let mut d = DataObject::new();
            d.put_string("pub_key", &pub_key);
            ::flowlang::rustcmd::RustCmd::call("jskoxr195fc4b83b4k202", d).get_string("a")
        }

        pub fn fetch(storeid: String, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("storeid", &storeid);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("lkphmi18ec55a27c3y4f", d).get_object("a")
        }

        pub fn get(uuid: String, storeid: String) -> String {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("storeid", &storeid);
            ::flowlang::rustcmd::RustCmd::call("ztitoz18ec5ba6e67l128", d).get_string("a")
        }

        pub fn init() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("sngjmi195f8ca2468r611", d).get_object("a")
        }

        pub fn nfs_mount(remote: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("remote", &remote);
            ::flowlang::rustcmd::RustCmd::call("rppxxn1911dc551bbt678", d).get_object("a")
        }

        pub fn nfs_save() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("myzqwi1911dca5c68m686", d).get_object("a")
        }

        pub fn put(uuid: String, path: String) -> String {
            let mut d = DataObject::new();
            d.put_string("uuid", &uuid);
            d.put_string("path", &path);
            ::flowlang::rustcmd::RustCmd::call("zppnun18ec59bd0acke2", d).get_string("a")
        }

        pub fn store(len: i64, nn_sessionid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_int("len", len);
            d.put_string("nn_sessionid", &nn_sessionid);
            ::flowlang::rustcmd::RustCmd::call("hgthyv18ec52c5298h297", d).get_object("a")
        }

    }
}

pub mod trainmore {
    pub mod common {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn default_bad_tags() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("xtojkw195d8a0dd79z29d", d).get_array("a")
        }

        pub fn download_checkpoint(checkpoint: String) -> String {
            let mut d = DataObject::new();
            d.put_string("checkpoint", &checkpoint);
            ::flowlang::rustcmd::RustCmd::call("mwjpgg195d8d8b661w82", d).get_string("a")
        }

        pub fn install_realesrgan() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("tmuxqz195d2bfcdf8rfe", d).get_object("a")
        }

        pub fn install_smiling_wolf() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pjwltt195d2bed70eqf9", d).get_object("a")
        }

        pub fn load_dataset_tags(dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            ::flowlang::rustcmd::RustCmd::call("uomzun195d3068f32x1a0", d).get_object("a")
        }

        pub fn parse_tags(tags: DataObject, bad_tags: DataArray) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("tags", tags);
            d.put_array("bad_tags", bad_tags);
            ::flowlang::rustcmd::RustCmd::call("ymhvwp195d894a31bw27a", d).get_object("a")
        }

        pub fn pg_bad_tags() -> DataArray {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("lzwysi195d899877eg287", d).get_array("a")
        }

        pub fn pull_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("oosgmy195d2b439f9hdb", d).get_object("a")
        }

        pub fn tags_to_prompt(o: DataObject, trigger: String, gender: String, num_tags: i64, random: bool) -> String {
            let mut d = DataObject::new();
            d.put_object("o", o);
            d.put_string("trigger", &trigger);
            d.put_string("gender", &gender);
            d.put_int("num_tags", num_tags);
            d.put_boolean("random", random);
            ::flowlang::rustcmd::RustCmd::call("tmukxz195d89cb3aaj291", d).get_string("a")
        }

        pub fn write_lora_tags(lora_path: String, tags: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("lora_path", &lora_path);
            d.put_object("tags", tags);
            ::flowlang::rustcmd::RustCmd::call("jhllsn195d3080ae7h1a6", d).get_object("a")
        }

        pub fn get_gpu_name() -> String {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("iruzjh19d106046fco1287", d).get_string("a")
        }

        pub fn capture_captions(jobid: String, captions: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_string("jobid", &jobid);
            d.put_object("captions", captions);
            ::flowlang::rustcmd::RustCmd::call("kzpqmw1a035f641a9u1", d).get_string("a")
        }

        pub fn restore_captions(storeid: String, jobid: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("storeid", &storeid);
            d.put_string("jobid", &jobid);
            ::flowlang::rustcmd::RustCmd::call("mhppnt1a035f687d3p3", d).get_object("a")
        }

        pub fn ensure_trigger(dir: String, trigger: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("trigger", &trigger);
            ::flowlang::rustcmd::RustCmd::call("prrjlt1a0364b5673v1", d).get_object("a")
        }

        pub fn load_user_captions(dir: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            ::flowlang::rustcmd::RustCmd::call("totsmo1a03e84382bs1", d).get_object("a")
        }

        pub fn qwenvl_captions(imgdir: String, cached: DataObject, trigger: String, musubi: String, model: String, bashcmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("imgdir", &imgdir);
            d.put_object("cached", cached);
            d.put_string("trigger", &trigger);
            d.put_string("musubi", &musubi);
            d.put_string("model", &model);
            d.put_string("bashcmd", &bashcmd);
            ::flowlang::rustcmd::RustCmd::call("yvurpl1a168469ddfv17da", d).get_object("a")
        }

        pub fn aitk_datasets(src: String, tiers_root: String, resolutions: DataArray, max_upscale: f64, lowres_tag: String, caption_dropout: f64) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("src", &src);
            d.put_string("tiers_root", &tiers_root);
            d.put_array("resolutions", resolutions);
            d.put_float("max_upscale", max_upscale);
            d.put_string("lowres_tag", &lowres_tag);
            d.put_float("caption_dropout", caption_dropout);
            ::flowlang::rustcmd::RustCmd::call("pizsoj1a17a8710cfw4f7", d).get_object("a")
        }

    }
    pub mod ernie {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("syhsuv19daf9d1032y62f", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ykxptg19daf9f5ffeq637", d).get_string("a")
        }

    }
    pub mod flux {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("mkvtvi195d876081el231", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ygknil195d882e57dz250", d).get_string("a")
        }

    }
    pub mod flux2 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("oozopi19acb6eab1dk30e9", d).get_object("a")
        }

        pub fn install_klein() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("nxkliu19ce95c43e9x26a", d).get_object("a")
        }

        pub fn train(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("hplmny19ad08654c6r3c30", d).get_object("a")
        }

        pub fn train_klein(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("rzyhls19ce9aa8cfat32", d).get_string("a")
        }

    }
    pub mod hunyuan {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("srzklw195d2bc9dc8uf1", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("jlqxhy195d2c4eee3p10d", d).get_string("a")
        }

    }
    pub mod ideogram4 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("urkkvn19f056f3fd4wf1d", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("opjugz19f057286acwf28", d).get_string("a")
        }

        pub fn add_trigger_to_captions(dir: String, trigger: String) -> bool {
            let mut d = DataObject::new();
            d.put_string("dir", &dir);
            d.put_string("trigger", &trigger);
            ::flowlang::rustcmd::RustCmd::call("gytzkj19f14a28084j60", d).get_boolean("a")
        }

    }
    pub mod ltx2 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn caption_videos(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("wluwlt19c11fcdf4as72", d).get_object("a")
        }

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("pvtpgn19c0599c05fg174", d).get_object("a")
        }

        pub fn process_dataset(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("lmnyzz19c159bea59s87", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("tjllqw19c15b128b2nb8", d).get_string("a")
        }

    }
    pub mod qweni {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("rlspsi1996328c3abm227", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("kuoris199633b56d6g253", d).get_string("a")
        }

        pub fn captions(imgdir: String, cached: DataObject, trigger: String, musubi: String, model: String, bashcmd: String) -> DataObject {
            let mut d = DataObject::new();
            d.put_string("imgdir", &imgdir);
            d.put_object("cached", cached);
            d.put_string("trigger", &trigger);
            d.put_string("musubi", &musubi);
            d.put_string("model", &model);
            d.put_string("bashcmd", &bashcmd);
            ::flowlang::rustcmd::RustCmd::call("kphwgq1a168b20a88w195", d).get_object("a")
        }

    }
    pub mod sdxl {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hhvrpk195d8ccd7eco61", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("httuto195d8d49d13h75", d).get_string("a")
        }

    }
    pub mod trainmore {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn dataset_to_lora(job: DataObject) -> DataObject {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("rrhzxh195d2aefa0fobf", d).get_object("a")
        }

    }
    pub mod wan {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("vuigvv1964404049aw156", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("xpniiq19648ed99a9qc8", d).get_string("a")
        }

    }
    pub mod wan22 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hlvtqh198f0b16bffoa64", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("knjqvm198f0c076a8ia87", d).get_string("a")
        }

    }
    pub mod zimg {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("hqwiyi19af00bc9ecyab2", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ptimix19af0299c34naf6", d).get_string("a")
        }

    }
    pub mod krea2 {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("wxrkqx19f38c73d93q1ef", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("pgnpnk19f47d33bf7n382", d).get_string("a")
        }

    }
    pub mod moss {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("suktvk1a1738fc325m141", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("ivlrqn1a173908515q147", d).get_string("a")
        }

    }
    pub mod h3img {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn install() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("oiwwui1a233e81724n5", d).get_object("a")
        }

        pub fn train(job: DataObject) -> String {
            let mut d = DataObject::new();
            d.put_object("job", job);
            ::flowlang::rustcmd::RustCmd::call("klyuvh1a233e901e3x8", d).get_string("a")
        }

    }
}

pub mod workspace {
    pub mod workspace {
        use ::ndata::dataobject::DataObject;
        use ::ndata::dataarray::DataArray;
        use ::ndata::databytes::DataBytes;
        use ::ndata::data::Data;

        pub fn stats() -> DataObject {
            let d = DataObject::new();
            ::flowlang::rustcmd::RustCmd::call("suhstn1a0fc98ffc1me27", d).get_object("a")
        }

    }
}

