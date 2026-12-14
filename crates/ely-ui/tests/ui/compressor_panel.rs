//! 1352 CompressorPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{compressor_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_panel().points(vec![0.0, 0.0, 0.6, 0.6, 1.0, 0.75]).threshold(-18.0).ratio(4.0).times(vec![0.2, 0.5]).reduction(0.25))))
}

#[test]
fn compressor_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Threshold").unwrap(), "missing {}; on screen: {:?}", "label:Threshold", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_CURVE".into(), "QV0S0".into()), ("CP_GR".into(), "QV1S0".into()), ("CP_GR_READOUT".into(), "QV2S0 {value}".into()), ("CP_PRESETS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("CP_RATIO".into(), "QV4S0".into()), ("CP_THRESHOLD".into(), "QV5S0".into()), ("CP_TIMES".into(), "QV6S0 | QV6S1 | QV6S2 {outer} {inner}".into()), ("CP_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_panel().points(vec![0.0, 0.0, 0.6, 0.6, 1.0, 0.75]).threshold(-18.0).ratio(4.0).times(vec![0.2, 0.5]).reduction(0.25))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_panel().points(vec![0.0, 0.0, 0.6, 0.6, 1.0, 0.75]).threshold(-18.0).ratio(4.0).times(vec![0.2, 0.5]).reduction(0.25))))
}

#[test]
fn compressor_panel_overrides_copy() {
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
