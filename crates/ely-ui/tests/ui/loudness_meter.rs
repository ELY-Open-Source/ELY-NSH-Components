//! 1301 LoudnessMeter: generated from compose; renders and answers its checks.

use ely_nsh_audio::{loudness_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loudness_meter().momentary(-12.0).integrated(-14.2).range(6.5).peak(-1.1).history(vec![-15.0, -13.5]).on_target(move |i: &u32| said.set(format!("target {i}").into())))))
}

#[test]
fn loudness_meter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-14.2").unwrap(), "missing {}; on screen: {:?}", "text:-14.2", app.screen().texts());
    app.press("text:BROADCAST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:target 1").unwrap(), "missing {}; on screen: {:?}", "text:said:target 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LM_FIGURES".into(), "QV0S0".into()), ("LM_HISTORY".into(), "QV1S0".into()), ("LM_MOMENTARY".into(), "QV2S0".into()), ("LM_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("LM_READOUT".into(), "QV4S0 {value}".into()), ("LM_RESET".into(), "QV5S0".into()), ("LM_SHORT".into(), "QV6S0".into()), ("LM_TARGET".into(), "QV7S0".into()), ("LM_TARGETS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("LM_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loudness_meter().momentary(-12.0).integrated(-14.2).range(6.5).peak(-1.1).history(vec![-15.0, -13.5]).on_target(move |i: &u32| said.set(format!("target {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loudness_meter().momentary(-12.0).integrated(-14.2).range(6.5).peak(-1.1).history(vec![-15.0, -13.5]).on_target(move |i: &u32| said.set(format!("target {i}").into())))))
}

#[test]
fn loudness_meter_overrides_copy() {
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
