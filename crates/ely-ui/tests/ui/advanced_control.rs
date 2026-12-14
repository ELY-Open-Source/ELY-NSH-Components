//! 2291 AdvancedControl: generated from compose; renders and answers its checks.

use ely_nsh_industry::{advanced_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(advanced_control().names(vec!["Top temp".into()]).values(vec![0.6]).targets(vec![0.5]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn advanced_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSED LOOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AC_MODE".into(), "QV0S0".into()), ("AC_MODES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AC_VARIABLES".into(), "QV2S0".into()), ("AC_WORDS".into(), "QV3S0 {name} {value} | QV3S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(advanced_control().names(vec!["Top temp".into()]).values(vec![0.6]).targets(vec![0.5]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(advanced_control().names(vec!["Top temp".into()]).values(vec![0.6]).targets(vec![0.5]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn advanced_control_overrides_copy() {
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
