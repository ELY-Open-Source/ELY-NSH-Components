//! 2471 SignalTiming: generated from compose; renders and answers its checks.

use ely_nsh_gov::{signal_timing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signal_timing().junction("5th and Main").phases(vec!["North-south".into(), "East-west".into()]).greens(vec![40.0, 30.0]).on_apply(move |g: &Vec<f64>| said.set(format!("apply {}", g.len()).into())))))
}

#[test]
fn signal_timing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^5th and Main$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^5th and Main$/i", app.screen().texts());
    app.press("text:APPLY TIMING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 2").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_APPLY".into(), "QV0S0".into()), ("ST_CATEGORY".into(), "QV1S0".into()), ("ST_CYCLE".into(), "QV2S0 {s}".into()), ("ST_GREEN".into(), "QV3S0".into()), ("ST_PHASE".into(), "QV4S0".into()), ("ST_SECONDS".into(), "QV5S0 {value}".into()), ("ST_SPLIT".into(), "QV6S0".into()), ("ST_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signal_timing().junction("5th and Main").phases(vec!["North-south".into(), "East-west".into()]).greens(vec![40.0, 30.0]).on_apply(move |g: &Vec<f64>| said.set(format!("apply {}", g.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signal_timing().junction("5th and Main").phases(vec!["North-south".into(), "East-west".into()]).greens(vec![40.0, 30.0]).on_apply(move |g: &Vec<f64>| said.set(format!("apply {}", g.len()).into())))))
}

#[test]
fn signal_timing_overrides_copy() {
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
