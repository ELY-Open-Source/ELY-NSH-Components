//! 1020 LibraryLoan: generated from compose; renders and answers its checks.

use ely_nsh_education::{library_loan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(library_loan().card("2900112345").rows(vec![vec!["Dune".into(), "12 Dec".into(), "1 of 3".into()]]).on_renew(move |i: &u32| said.set(format!("renew {i}").into()))))
}

#[test]
fn library_loan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Dune").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RENEW SELECTED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew 0").unwrap(), "missing {}; on screen: {:?}", "text:said:renew 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LL_CARD".into(), "QV0S0".into()), ("LL_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("LL_CURRENCY".into(), "QV2S0".into()), ("LL_EMPTY".into(), "QV3S0".into()), ("LL_FINES".into(), "QV4S0".into()), ("LL_LABEL".into(), "QV5S0".into()), ("LL_RENEW".into(), "QV6S0".into()), ("LL_RENEW_ALL".into(), "QV7S0".into()), ("LL_SORT".into(), "QV8S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(library_loan().card("2900112345").rows(vec![vec!["Dune".into(), "12 Dec".into(), "1 of 3".into()]]).on_renew(move |i: &u32| said.set(format!("renew {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(library_loan().card("2900112345").rows(vec![vec!["Dune".into(), "12 Dec".into(), "1 of 3".into()]]).on_renew(move |i: &u32| said.set(format!("renew {i}").into()))))
}

#[test]
fn library_loan_overrides_copy() {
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
