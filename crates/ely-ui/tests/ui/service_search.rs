//! 2414 ServiceSearch: generated from compose; renders and answers its checks.

use ely_nsh_gov::{service_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_search().services(vec!["Renew a passport".into(), "Register a birth".into()]).departments(vec!["Exit and Entry".into(), "Civil Affairs".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn service_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Exit and Entry$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Exit and Entry$/i", app.screen().texts());
    app.press("text:/^Register a birth$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_CLEAR".into(), "QV0S0".into()), ("SE_COLUMNS".into(), "QV1S0 | QV1S1".into()), ("SE_GO".into(), "QV2S0".into()), ("SE_HINT".into(), "QV3S0".into()), ("SE_NONE".into(), "QV4S0".into()), ("SE_RECENT".into(), "QV5S0".into()), ("SE_RESULTS".into(), "QV6S0".into()), ("SE_SCOPE".into(), "QV7S0".into()), ("SE_SCOPES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("SE_SORT".into(), "QV9S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_search().services(vec!["Renew a passport".into(), "Register a birth".into()]).departments(vec!["Exit and Entry".into(), "Civil Affairs".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_search().services(vec!["Renew a passport".into(), "Register a birth".into()]).departments(vec!["Exit and Entry".into(), "Civil Affairs".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn service_search_overrides_copy() {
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
