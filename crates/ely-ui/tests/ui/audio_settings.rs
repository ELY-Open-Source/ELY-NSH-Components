//! 1658 AudioSettings: generated from compose; renders and answers its checks.

use ely_nsh_car::{audio_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_settings().levels(vec![2.0, 0.0, -1.0, 0.0]).balance(vec![0.5, 0.5]))))
}

#[test]
fn audio_settings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Balance and fade/i").unwrap(), "missing {}; on screen: {:?}", "label:/Balance and fade/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_AXES".into(), "QV0S0 | QV0S1 | QV0S2 {x} {y} | QV0S3".into()), ("AU_BALANCE".into(), "QV1S0".into()), ("AU_BANDS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("AU_TONE".into(), "QV3S0".into()), ("AU_WORDS".into(), "QV4S0 | QV4S1 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_settings().levels(vec![2.0, 0.0, -1.0, 0.0]).balance(vec![0.5, 0.5]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_settings().levels(vec![2.0, 0.0, -1.0, 0.0]).balance(vec![0.5, 0.5]))))
}

#[test]
fn audio_settings_overrides_copy() {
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
