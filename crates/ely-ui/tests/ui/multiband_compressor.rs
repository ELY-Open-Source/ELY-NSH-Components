//! 1363 MultibandCompressor: generated from compose; renders and answers its checks.

use ely_nsh_audio::{multiband_compressor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multiband_compressor().crossovers(vec![200.0, 3000.0]).thresholds(vec![0.6, 0.5, 0.7]).reductions(vec![0.2, 0.5, 0.1]))))
}

#[test]
fn multiband_compressor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CROSSOVER POINTS").unwrap(), "missing {}; on screen: {:?}", "text:CROSSOVER POINTS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MC_BANDS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("MC_HZ".into(), "QV1S0 {value}".into()), ("MC_READOUT".into(), "QV2S0 {value}".into()), ("MC_SPLIT".into(), "QV3S0".into()), ("MC_THRESHOLDS".into(), "QV4S0".into()), ("MC_THUMBS".into(), "QV5S0 | QV5S1".into()), ("MC_WORDS".into(), "QV6S0 | QV6S1 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multiband_compressor().crossovers(vec![200.0, 3000.0]).thresholds(vec![0.6, 0.5, 0.7]).reductions(vec![0.2, 0.5, 0.1]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multiband_compressor().crossovers(vec![200.0, 3000.0]).thresholds(vec![0.6, 0.5, 0.7]).reductions(vec![0.2, 0.5, 0.1]))))
}

#[test]
fn multiband_compressor_overrides_copy() {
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
