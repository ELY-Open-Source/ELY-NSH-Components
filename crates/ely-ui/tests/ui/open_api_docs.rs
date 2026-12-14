//! 1220 OpenApiDocs: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{open_api_docs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(open_api_docs().tags(vec!["Users".into()]).endpoints(vec!["GET /users".into(), "POST /users".into()]).members(vec![0, 0]).summaries(vec!["Lists users".into(), "Adds a user".into()]).examples(vec!["[]".into(), "{}".into()]).on_select(move |i: &u32| said.set(format!("doc {i}").into())))))
}

#[test]
fn open_api_docs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^post .users$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Adds a user").unwrap(), "missing {}; on screen: {:?}", "text:Adds a user", app.screen().texts());
    assert!(app.screen().matches("text:said:doc 1").unwrap(), "missing {}; on screen: {:?}", "text:said:doc 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OD_COPY".into(), "QV0S0".into()), ("OD_EXAMPLE".into(), "QV1S0".into()), ("OD_FOOTER".into(), "QV2S0".into()), ("OD_LABEL".into(), "QV3S0".into()), ("OD_TOGGLE".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(open_api_docs().tags(vec!["Users".into()]).endpoints(vec!["GET /users".into(), "POST /users".into()]).members(vec![0, 0]).summaries(vec!["Lists users".into(), "Adds a user".into()]).examples(vec!["[]".into(), "{}".into()]).on_select(move |i: &u32| said.set(format!("doc {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(open_api_docs().tags(vec!["Users".into()]).endpoints(vec!["GET /users".into(), "POST /users".into()]).members(vec![0, 0]).summaries(vec!["Lists users".into(), "Adds a user".into()]).examples(vec!["[]".into(), "{}".into()]).on_select(move |i: &u32| said.set(format!("doc {i}").into())))))
}

#[test]
fn open_api_docs_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
