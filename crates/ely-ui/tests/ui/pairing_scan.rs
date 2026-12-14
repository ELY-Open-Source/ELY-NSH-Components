//! 1597 PairingScan: generated from compose; renders and answers its checks.

use ely_nsh_home::{pairing_scan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pairing_scan().on_search(move |v: &bool| said.set(format!("search {v}").into())))))
}

#[test]
fn pairing_scan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO DEVICES FOUND YET.").unwrap(), "missing {}; on screen: {:?}", "text:NO DEVICES FOUND YET.", app.screen().texts());
    app.press("text:SCAN AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search true").unwrap(), "missing {}; on screen: {:?}", "text:said:search true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_AGAIN".into(), "QV0S0".into()), ("PS_EMPTY".into(), "QV1S0".into()), ("PS_FOUND".into(), "QV2S0".into()), ("PS_SEARCHING".into(), "QV3S0".into()), ("PS_STOP".into(), "QV4S0".into()), ("PS_STOPPED".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pairing_scan().on_search(move |v: &bool| said.set(format!("search {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pairing_scan().on_search(move |v: &bool| said.set(format!("search {v}").into())))))
}

#[test]
fn pairing_scan_overrides_copy() {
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
