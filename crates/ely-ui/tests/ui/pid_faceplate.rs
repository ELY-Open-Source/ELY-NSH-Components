//! 2193 PidFaceplate: generated from compose; renders and answers its checks.

use ely_nsh_industry::{pid_faceplate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pid_faceplate().tag("FIC-12").pv(48.0).sp(50.0).out(62.0).gains(vec![1.2, 0.4, 0.0]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn pid_faceplate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FIC-12").unwrap(), "missing {}; on screen: {:?}", "text:FIC-12", app.screen().texts());
    app.press("text:MANUAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 0").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PD_GAINS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("PD_MODE".into(), "QV1S0".into()), ("PD_MODES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("PD_PERCENT".into(), "QV3S0 {n}".into()), ("PD_PV".into(), "QV4S0".into()), ("PD_READINGS".into(), "QV5S0".into()), ("PD_READOUT".into(), "QV6S0 {value}".into()), ("PD_SP".into(), "QV7S0".into()), ("PD_TERMS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("PD_THUMB".into(), "QV9S0 {value}".into()), ("PD_TUNING".into(), "QV10S0".into()), ("PD_WORDS".into(), "QV11S0 {name} {value} | QV11S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pid_faceplate().tag("FIC-12").pv(48.0).sp(50.0).out(62.0).gains(vec![1.2, 0.4, 0.0]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pid_faceplate().tag("FIC-12").pv(48.0).sp(50.0).out(62.0).gains(vec![1.2, 0.4, 0.0]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn pid_faceplate_overrides_copy() {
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
