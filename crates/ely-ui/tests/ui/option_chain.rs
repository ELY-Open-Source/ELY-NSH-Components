//! 0375 OptionChain: generated from compose; renders and answers its checks.

use ely_nsh_finance::{option_chain};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_chain().expiries(vec!["JUN 20".into()]).rows(vec![vec!["4.10".into(), "4.20".into(), "185".into(), "0.80".into(), "0.85".into()]])
    .on_select(move |i: &u32| said.set(format!("strike {i}").into()))))
}

#[test]
fn option_chain_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:185").unwrap(), "missing {}; on screen: {:?}", "text:185", app.screen().texts());
    app.press("text:185").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:strike 0").unwrap(), "missing {}; on screen: {:?}", "text:said:strike 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OC_CALL_ASK".into(), "QV0S0".into()), ("OC_CALL_BID".into(), "QV1S0".into()), ("OC_EMPTY".into(), "QV2S0".into()), ("OC_EXPIRY".into(), "QV3S0".into()), ("OC_PICK".into(), "QV4S0".into()), ("OC_PUT_ASK".into(), "QV5S0".into()), ("OC_PUT_BID".into(), "QV6S0".into()), ("OC_STRIKE".into(), "QV7S0".into()), ("OC_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_chain().expiries(vec!["JUN 20".into()]).rows(vec![vec!["4.10".into(), "4.20".into(), "185".into(), "0.80".into(), "0.85".into()]])
    .on_select(move |i: &u32| said.set(format!("strike {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_chain().expiries(vec!["JUN 20".into()]).rows(vec![vec!["4.10".into(), "4.20".into(), "185".into(), "0.80".into(), "0.85".into()]])
    .on_select(move |i: &u32| said.set(format!("strike {i}").into()))))
}

#[test]
fn option_chain_overrides_copy() {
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
