//! 1302 CorrelationMeter: generated from compose; renders and answers its checks.

use ely_nsh_audio::{correlation_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(correlation_meter().value(-0.4).level(0.6))))
}

#[test]
fn correlation_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PHASE CORRELATION LOW").unwrap(), "missing {}; on screen: {:?}", "text:PHASE CORRELATION LOW", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_NEEDLE".into(), "QV0S0".into()), ("CO_OK".into(), "QV1S0".into()), ("CO_SCALE".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("CO_SCOPE".into(), "QV3S0".into()), ("CO_WARN".into(), "QV4S0".into()), ("CO_WARN_BODY".into(), "QV5S0".into()), ("CO_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 {value} | QV6S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(correlation_meter().value(-0.4).level(0.6))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(correlation_meter().value(-0.4).level(0.6))))
}

#[test]
fn correlation_meter_overrides_copy() {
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
