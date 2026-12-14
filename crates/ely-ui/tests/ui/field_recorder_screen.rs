//! 1347 FieldRecorderScreen: generated from compose; renders and answers its checks.

use ely_nsh_audio::{field_recorder_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(field_recorder_screen().lines(vec!["ZOOM0042.WAV".into(), "48K 24BIT".into()]).levels(vec![-12.0, -14.0]).battery(0.6))))
}

#[test]
fn field_recorder_screen_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/ZOOM0042/").unwrap(), "missing {}; on screen: {:?}", "label:/ZOOM0042/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FR_BATTERY".into(), "QV0S0".into()), ("FR_BATTERY_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 {value}".into()), ("FR_LEVELS".into(), "QV2S0".into()), ("FR_LEVEL_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {value}".into()), ("FR_REC".into(), "QV4S0".into()), ("FR_REC_OFF".into(), "QV5S0".into()), ("FR_REC_ON".into(), "QV6S0".into()), ("FR_SCREEN".into(), "QV7S0".into()), ("FR_SIDES".into(), "QV8S0 | QV8S1".into()), ("FR_WORDS".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(field_recorder_screen().lines(vec!["ZOOM0042.WAV".into(), "48K 24BIT".into()]).levels(vec![-12.0, -14.0]).battery(0.6))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(field_recorder_screen().lines(vec!["ZOOM0042.WAV".into(), "48K 24BIT".into()]).levels(vec![-12.0, -14.0]).battery(0.6))))
}

#[test]
fn field_recorder_screen_overrides_copy() {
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
