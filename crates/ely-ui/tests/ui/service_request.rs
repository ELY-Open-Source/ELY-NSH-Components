//! 2388 ServiceRequest: generated from compose; renders and answers its checks.

use ely_nsh_energy::{service_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_request().steps(vec!["Request received".into()]).times(vec!["Dec 2".into()]).on_new(move || said.set("new".into())))))
}

#[test]
fn service_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Request received/i").unwrap(), "missing {}; on screen: {:?}", "text:/Request received/i", app.screen().texts());
    app.press("text:NEW REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new").unwrap(), "missing {}; on screen: {:?}", "text:said:new", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_NEW".into(), "QV0S0".into()), ("SR_NOW".into(), "QV1S0".into()), ("SR_PROGRESS".into(), "QV2S0".into()), ("SR_TABS".into(), "QV3S0 | QV3S1".into()), ("SR_VIEWS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_request().steps(vec!["Request received".into()]).times(vec!["Dec 2".into()]).on_new(move || said.set("new".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_request().steps(vec!["Request received".into()]).times(vec!["Dec 2".into()]).on_new(move || said.set("new".into())))))
}

#[test]
fn service_request_overrides_copy() {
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
