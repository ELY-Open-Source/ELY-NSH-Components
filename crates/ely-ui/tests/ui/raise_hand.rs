//! 0952 RaiseHand: generated from compose; renders and answers its checks.

use ely_nsh_education::{raise_hand};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(raise_hand().names(vec!["Omar".into(), "Lina".into()]).waits(vec!["2 min".into(), "1 min".into()]).on_call(move |i: &u32| said.set(format!("call {i}").into()))))
}

#[test]
fn raise_hand_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call 0").unwrap(), "missing {}; on screen: {:?}", "text:said:call 0", app.screen().texts());
    assert!(!app.screen().matches("text:OMAR").unwrap(), "still shows {}; on screen: {:?}", "text:OMAR", app.screen().texts());
    assert!(app.screen().matches("text:LINA").unwrap(), "missing {}; on screen: {:?}", "text:LINA", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RH_ANNOUNCE".into(), "QV0S0 {n}".into()), ("RH_CLEAR".into(), "QV1S0".into()), ("RH_COUNT".into(), "QV2S0".into()), ("RH_EMPTY".into(), "QV3S0".into()), ("RH_LABEL".into(), "QV4S0".into()), ("RH_NEXT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(raise_hand().names(vec!["Omar".into(), "Lina".into()]).waits(vec!["2 min".into(), "1 min".into()]).on_call(move |i: &u32| said.set(format!("call {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(raise_hand().names(vec!["Omar".into(), "Lina".into()]).waits(vec!["2 min".into(), "1 min".into()]).on_call(move |i: &u32| said.set(format!("call {i}").into()))))
}

#[test]
fn raise_hand_overrides_copy() {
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
