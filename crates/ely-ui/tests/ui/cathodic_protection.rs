//! 2409 CathodicProtection: generated from compose; renders and answers its checks.

use ely_nsh_energy::{cathodic_protection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cathodic_protection().posts(vec!["TP-12".into(), "TP-13".into()]).energized(vec![-1120.0, -980.0]).instant(vec![-910.0, -812.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn cathodic_protection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:-812").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CX_COLUMNS".into(), "QV0S0 | QV0S1".into()), ("CX_EMPTY".into(), "QV1S0".into()), ("CX_FAILING".into(), "QV2S0".into()), ("CX_MV".into(), "QV3S0".into()), ("CX_SERIES".into(), "QV4S0 | QV4S1".into()), ("CX_SORT".into(), "QV5S0 {column}".into()), ("CX_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cathodic_protection().posts(vec!["TP-12".into(), "TP-13".into()]).energized(vec![-1120.0, -980.0]).instant(vec![-910.0, -812.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cathodic_protection().posts(vec!["TP-12".into(), "TP-13".into()]).energized(vec![-1120.0, -980.0]).instant(vec![-910.0, -812.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn cathodic_protection_overrides_copy() {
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
