//! 1310 ChannelEq: generated from compose; renders and answers its checks.

use ely_nsh_audio::{channel_eq};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).spectrum(vec![0.5, 0.6, 0.4]))))
}

#[test]
fn channel_eq_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1K/i").unwrap(), "missing {}; on screen: {:?}", "text:/1K/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CQ_BANDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("CQ_CURVE".into(), "QV1S0".into()), ("CQ_MODES".into(), "QV2S0 | QV2S1".into()), ("CQ_SPECTRUM".into(), "QV3S0".into()), ("CQ_SPECTRUM_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 {freq} {db}".into()), ("CQ_WORDS".into(), "QV5S0 {band} {freq} {gain} | QV5S1 | QV5S2 {band}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).spectrum(vec![0.5, 0.6, 0.4]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).spectrum(vec![0.5, 0.6, 0.4]))))
}

#[test]
fn channel_eq_overrides_copy() {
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
