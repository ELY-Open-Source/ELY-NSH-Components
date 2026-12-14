//! 0370 IndicatorPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{indicator_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(indicator_panel().studies(vec![vec![40.0, 55.0, 62.0]]).period(14.0).on_period(move |v: &f32| said.set(format!("period {v}").into()))))
}

#[test]
fn indicator_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("label:Lookback period").unwrap(), "missing {}; on screen: {:?}", "label:Lookback period", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 15").unwrap(), "missing {}; on screen: {:?}", "text:said:period 15", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IP_MACD".into(), "QV0S0".into()), ("IP_PERIOD".into(), "QV1S0".into()), ("IP_RSI".into(), "QV2S0".into()), ("IP_STOCH".into(), "QV3S0".into()), ("IP_STUDY".into(), "QV4S0".into()), ("IP_TITLE".into(), "QV5S0".into()), ("IP_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(indicator_panel().studies(vec![vec![40.0, 55.0, 62.0]]).period(14.0).on_period(move |v: &f32| said.set(format!("period {v}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(indicator_panel().studies(vec![vec![40.0, 55.0, 62.0]]).period(14.0).on_period(move |v: &f32| said.set(format!("period {v}").into()))))
}

#[test]
fn indicator_panel_overrides_copy() {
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
