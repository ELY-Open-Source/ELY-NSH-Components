//! 1348 TunerDisplay: generated from compose; renders and answers its checks.

use ely_nsh_audio::{tuner_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tuner_display().note("F#").cents(1.0).tunings(vec!["Standard".into()]))))
}

#[test]
fn tuner_display_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/ F #$/").unwrap(), "missing {}; on screen: {:?}", "label:/ F #$/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TU_CHECKED".into(), "QV0S0 {item}".into()), ("TU_IN_TUNE".into(), "QV1S0".into()), ("TU_NEEDLE".into(), "QV2S0".into()), ("TU_NOTE".into(), "QV3S0".into()), ("TU_OFF".into(), "QV4S0".into()), ("TU_ON".into(), "QV5S0".into()), ("TU_PICK".into(), "QV6S0".into()), ("TU_SCALE".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("TU_TUNING".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tuner_display().note("F#").cents(1.0).tunings(vec!["Standard".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tuner_display().note("F#").cents(1.0).tunings(vec!["Standard".into()]))))
}

#[test]
fn tuner_display_overrides_copy() {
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
