//! 1364 TransientShaper: generated from compose; renders and answers its checks.

use ely_nsh_audio::{transient_shaper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transient_shaper().peaks(vec![1.0, 0.4, 0.1]).duration(0.5).attack(30.0).sustain(-20.0))))
}

#[test]
fn transient_shaper_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+30/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+30/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TX_ATTACK".into(), "QV0S0".into()), ("TX_SUMMARY".into(), "QV1S0 {attack} {sustain}".into()), ("TX_SUSTAIN".into(), "QV2S0".into()), ("TX_WAVE".into(), "QV3S0".into()), ("TX_WORDS".into(), "QV4S0 {time} | QV4S1 {start} {end} | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transient_shaper().peaks(vec![1.0, 0.4, 0.1]).duration(0.5).attack(30.0).sustain(-20.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transient_shaper().peaks(vec![1.0, 0.4, 0.1]).duration(0.5).attack(30.0).sustain(-20.0))))
}

#[test]
fn transient_shaper_overrides_copy() {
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
