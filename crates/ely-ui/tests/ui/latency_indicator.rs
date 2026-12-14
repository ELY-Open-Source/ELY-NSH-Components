//! 1333 LatencyIndicator: generated from compose; renders and answers its checks.

use ely_nsh_audio::{latency_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(latency_indicator().input(5.8).output(7.1).buffers(vec!["128".into(), "256".into()]).on_buffer(move |i: &u32| said.set(format!("buffer {i}").into())))))
}

#[test]
fn latency_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.9").unwrap(), "missing {}; on screen: {:?}", "text:12.9", app.screen().texts());
    assert!(app.screen().matches("text:HIGH MONITORING LATENCY").unwrap(), "missing {}; on screen: {:?}", "text:HIGH MONITORING LATENCY", app.screen().texts());
    app.press("text:256").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buffer 1").unwrap(), "missing {}; on screen: {:?}", "text:said:buffer 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LA_BUFFER".into(), "QV0S0".into()), ("LA_FIGURES".into(), "QV1S0".into()), ("LA_FINE".into(), "QV2S0".into()), ("LA_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("LA_SLOW".into(), "QV4S0".into()), ("LA_SLOW_BODY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(latency_indicator().input(5.8).output(7.1).buffers(vec!["128".into(), "256".into()]).on_buffer(move |i: &u32| said.set(format!("buffer {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(latency_indicator().input(5.8).output(7.1).buffers(vec!["128".into(), "256".into()]).on_buffer(move |i: &u32| said.set(format!("buffer {i}").into())))))
}

#[test]
fn latency_indicator_overrides_copy() {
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
