//! 1236 ResourceDetail: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{resource_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_detail().name("web-1").terms(vec!["Zone".into()]).details(vec!["eu-1a".into()]).activity(vec!["Created".into()]).times(vec!["09:12".into()]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn resource_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:eu-1a").unwrap(), "missing {}; on screen: {:?}", "text:eu-1a", app.screen().texts());
    app.press("text:ACTIVITY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:09:12").unwrap(), "missing {}; on screen: {:?}", "text:09:12", app.screen().texts());
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RD_ACTIVITY".into(), "QV0S0".into()), ("RD_LATEST".into(), "QV1S0".into()), ("RD_MAIN".into(), "QV2S0".into()), ("RD_MORE".into(), "QV3S0".into()), ("RD_MORE_ITEMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("RD_PARTS".into(), "QV5S0".into()), ("RD_STATES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("RD_TABS".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_detail().name("web-1").terms(vec!["Zone".into()]).details(vec!["eu-1a".into()]).activity(vec!["Created".into()]).times(vec!["09:12".into()]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_detail().name("web-1").terms(vec!["Zone".into()]).details(vec!["eu-1a".into()]).activity(vec!["Created".into()]).times(vec!["09:12".into()]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn resource_detail_overrides_copy() {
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
