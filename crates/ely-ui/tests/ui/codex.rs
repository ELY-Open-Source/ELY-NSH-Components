//! 2123 Codex: generated from compose; renders and answers its checks.

use ely_nsh_game::{codex};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(codex().entries(vec!["Wyrm".into(), "Lich".into()]).found(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn codex_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LICH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
    assert!(app.screen().matches("text:UNDISCOVERED").unwrap(), "missing {}; on screen: {:?}", "text:UNDISCOVERED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CX_CLEAR".into(), "QV0S0".into()), ("CX_EMPTY".into(), "QV1S0".into()), ("CX_FILTER".into(), "QV2S0".into()), ("CX_HINT".into(), "QV3S0".into()), ("CX_KINDS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CX_NO_PICTURE".into(), "QV5S0".into()), ("CX_PICTURE".into(), "QV6S0".into()), ("CX_SEARCH".into(), "QV7S0".into()), ("CX_TITLE".into(), "QV8S0".into()), ("CX_UNKNOWN".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(codex().entries(vec!["Wyrm".into(), "Lich".into()]).found(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(codex().entries(vec!["Wyrm".into(), "Lich".into()]).found(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn codex_overrides_copy() {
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
