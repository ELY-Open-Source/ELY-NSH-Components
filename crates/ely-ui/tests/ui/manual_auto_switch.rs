//! 2199 ManualAutoSwitch: generated from compose; renders and answers its checks.

use ely_nsh_industry::{manual_auto_switch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(manual_auto_switch().tag("FIC-12").mode(1).on_change(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn manual_auto_switch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Automatic loop").unwrap(), "missing {}; on screen: {:?}", "text:Automatic loop", app.screen().texts());
    assert!(app.screen().matches("label:/Mode lock/").unwrap(), "missing {}; on screen: {:?}", "label:/Mode lock/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MA_HELD".into(), "QV0S0".into()), ("MA_HELD_OFF".into(), "QV1S0".into()), ("MA_HELD_ON".into(), "QV2S0".into()), ("MA_MEANINGS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("MA_MODES".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(manual_auto_switch().tag("FIC-12").mode(1).on_change(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(manual_auto_switch().tag("FIC-12").mode(1).on_change(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn manual_auto_switch_overrides_copy() {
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
