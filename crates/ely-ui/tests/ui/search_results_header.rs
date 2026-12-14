//! 0610 SearchResultsHeader: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{search_results_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_results_header().query("lamp").results(42).filters(vec!["OAK".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into()))))
}

#[test]
fn search_results_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LIST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_ADD".into(), "QV0S0".into()), ("SR_CLEAR".into(), "QV1S0".into()), ("SR_COUNT".into(), "QV2S0 {n}".into()), ("SR_DOWN".into(), "QV3S0".into()), ("SR_FILTERS".into(), "QV4S0".into()), ("SR_FOR".into(), "QV5S0 {query}".into()), ("SR_KEYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("SR_REMOVE".into(), "QV7S0 {name}".into()), ("SR_SORT".into(), "QV8S0".into()), ("SR_TRIGGER".into(), "QV9S0 {name} {field}".into()), ("SR_UP".into(), "QV10S0".into()), ("SR_VIEW".into(), "QV11S0".into()), ("SR_VIEWS".into(), "QV12S0 | QV12S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_results_header().query("lamp").results(42).filters(vec!["OAK".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_results_header().query("lamp").results(42).filters(vec!["OAK".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into()))))
}

#[test]
fn search_results_header_overrides_copy() {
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
