//! 2211 VibrationSpectrum: generated from compose; renders and answers its checks.

use ely_nsh_industry::{vibration_spectrum};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vibration_spectrum().name("M-7 DE").values(vec![0.2, 0.8, 0.3]).bands(vec!["1x".into(), "2x".into(), "3x".into()]).overall(7.4).limit(7.1))))
}

#[test]
fn vibration_spectrum_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:M-7 DE").unwrap(), "missing {}; on screen: {:?}", "text:M-7 DE", app.screen().texts());
    assert!(app.screen().matches("label:/Trip limit Over limit/").unwrap(), "missing {}; on screen: {:?}", "label:/Trip limit Over limit/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VS_ALARM".into(), "QV0S0".into()), ("VS_MODES".into(), "QV1S0 | QV1S1".into()), ("VS_OVER".into(), "QV2S0".into()), ("VS_OVERALL".into(), "QV3S0".into()), ("VS_TITLE".into(), "QV4S0".into()), ("VS_UNDER".into(), "QV5S0".into()), ("VS_UNIT".into(), "QV6S0".into()), ("VS_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 {freq} {db}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vibration_spectrum().name("M-7 DE").values(vec![0.2, 0.8, 0.3]).bands(vec!["1x".into(), "2x".into(), "3x".into()]).overall(7.4).limit(7.1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vibration_spectrum().name("M-7 DE").values(vec![0.2, 0.8, 0.3]).bands(vec!["1x".into(), "2x".into(), "3x".into()]).overall(7.4).limit(7.1))))
}

#[test]
fn vibration_spectrum_overrides_copy() {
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
