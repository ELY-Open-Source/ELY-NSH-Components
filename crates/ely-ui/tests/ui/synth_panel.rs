//! 1311 SynthPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{synth_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(synth_panel().patch("Glass Pad").controls(vec!["Cutoff".into(), "Drive".into()]).values(vec![0.6, 0.2]).octave(3))))
}

#[test]
fn synth_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/glass pad/i").unwrap(), "missing {}; on screen: {:?}", "label:/glass pad/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SY_KEYS".into(), "QV0S0".into()), ("SY_KEY_WORDS".into(), "QV1S0 {n} | QV1S1 | QV1S2 | QV1S3".into()), ("SY_READY".into(), "QV2S0".into()), ("SY_SCREEN".into(), "QV3S0".into()), ("SY_WORDS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(synth_panel().patch("Glass Pad").controls(vec!["Cutoff".into(), "Drive".into()]).values(vec![0.6, 0.2]).octave(3))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(synth_panel().patch("Glass Pad").controls(vec!["Cutoff".into(), "Drive".into()]).values(vec![0.6, 0.2]).octave(3))))
}

#[test]
fn synth_panel_overrides_copy() {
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
