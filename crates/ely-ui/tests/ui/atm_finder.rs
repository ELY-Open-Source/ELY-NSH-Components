//! 0586 AtmFinder: generated from compose; renders and answers its checks.

use ely_nsh_banking::{atm_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(atm_finder().names(vec!["PIER".into(), "MALL".into()]).points(vec![vec![3.0, 4.0], vec![0.6, 0.8]]).flags(vec![1, 2])
    .on_select(move |i: &u32| said.set(format!("atm {i}").into())))))
}

#[test]
fn atm_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FEE-FREE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:MALL").unwrap(), "still shows {}; on screen: {:?}", "text:MALL", app.screen().texts());
    app.press("text:PIER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:atm 0").unwrap(), "missing {}; on screen: {:?}", "text:said:atm 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AF_AWAY".into(), "QV0S0 {km}".into()), ("AF_DEPOSIT".into(), "QV1S0".into()), ("AF_EMPTY".into(), "QV2S0".into()), ("AF_FREE".into(), "QV3S0".into()), ("AF_MAP".into(), "QV4S0".into()), ("AF_NEAREST".into(), "QV5S0".into()), ("AF_SERIES".into(), "QV6S0".into()), ("AF_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(atm_finder().names(vec!["PIER".into(), "MALL".into()]).points(vec![vec![3.0, 4.0], vec![0.6, 0.8]]).flags(vec![1, 2])
    .on_select(move |i: &u32| said.set(format!("atm {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(atm_finder().names(vec!["PIER".into(), "MALL".into()]).points(vec![vec![3.0, 4.0], vec![0.6, 0.8]]).flags(vec![1, 2])
    .on_select(move |i: &u32| said.set(format!("atm {i}").into())))))
}

#[test]
fn atm_finder_overrides_copy() {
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
