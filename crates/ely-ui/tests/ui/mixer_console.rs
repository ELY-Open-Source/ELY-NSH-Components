//! 1292 MixerConsole: generated from compose; renders and answers its checks.

use ely_nsh_audio::{mixer_console};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mixer_console().channels(vec!["Kick".into(), "Bass".into()]).levels(vec![-6.0, -3.0, 0.0]).peaks(vec![-12.0, -8.0]))))
}

#[test]
fn mixer_console_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/kick/i").unwrap(), "missing {}; on screen: {:?}", "text:/kick/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MX_FADERS".into(), "QV0S0".into()), ("MX_FADER_WORDS".into(), "QV1S0 | QV1S1 {value}".into()), ("MX_PEAKS".into(), "QV2S0".into()), ("MX_PEAK_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {value}".into()), ("MX_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mixer_console().channels(vec!["Kick".into(), "Bass".into()]).levels(vec![-6.0, -3.0, 0.0]).peaks(vec![-12.0, -8.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mixer_console().channels(vec!["Kick".into(), "Bass".into()]).levels(vec![-6.0, -3.0, 0.0]).peaks(vec![-12.0, -8.0]))))
}

#[test]
fn mixer_console_overrides_copy() {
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
