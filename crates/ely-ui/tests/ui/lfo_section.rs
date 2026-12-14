//! 1316 LfoSection: generated from compose; renders and answers its checks.

use ely_nsh_audio::{lfo_section};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lfo_section().shapes(vec!["Sine".into(), "Saw".into()]).values(vec![2.0, 0.5]).targets(vec!["Cutoff".into(), "Pitch".into()]).on_retrigger(move |v: &bool| said.set(format!("retrigger {v}").into())))))
}

#[test]
fn lfo_section_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RETRIGGER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:retrigger true").unwrap(), "missing {}; on screen: {:?}", "text:said:retrigger true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LF_RETRIGGER".into(), "QV0S0".into()), ("LF_SHAPE".into(), "QV1S0".into()), ("LF_TARGET".into(), "QV2S0".into()), ("LF_TARGET_READOUT".into(), "QV3S0 {value}".into()), ("LF_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lfo_section().shapes(vec!["Sine".into(), "Saw".into()]).values(vec![2.0, 0.5]).targets(vec!["Cutoff".into(), "Pitch".into()]).on_retrigger(move |v: &bool| said.set(format!("retrigger {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lfo_section().shapes(vec!["Sine".into(), "Saw".into()]).values(vec![2.0, 0.5]).targets(vec!["Cutoff".into(), "Pitch".into()]).on_retrigger(move |v: &bool| said.set(format!("retrigger {v}").into())))))
}

#[test]
fn lfo_section_overrides_copy() {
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
