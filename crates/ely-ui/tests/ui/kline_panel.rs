//! 0369 KlinePanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{kline_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kline_panel().candles(vec![vec![1.0, 2.0, 0.5, 1.5]]).volume(vec![10.0]).on_interval(move |i: &u32| said.set(format!("interval {i}").into()))))
}

#[test]
fn kline_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1H").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:interval 2").unwrap(), "missing {}; on screen: {:?}", "text:said:interval 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KL_1D".into(), "QV0S0".into()), ("KL_1H".into(), "QV1S0".into()), ("KL_1M".into(), "QV2S0".into()), ("KL_5M".into(), "QV3S0".into()), ("KL_DOWN".into(), "QV4S0".into()), ("KL_INTERVAL".into(), "QV5S0".into()), ("KL_TITLE".into(), "QV6S0".into()), ("KL_UNIT".into(), "QV7S0".into()), ("KL_UP".into(), "QV8S0".into()), ("KL_VOLUME".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kline_panel().candles(vec![vec![1.0, 2.0, 0.5, 1.5]]).volume(vec![10.0]).on_interval(move |i: &u32| said.set(format!("interval {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kline_panel().candles(vec![vec![1.0, 2.0, 0.5, 1.5]]).volume(vec![10.0]).on_interval(move |i: &u32| said.set(format!("interval {i}").into()))))
}

#[test]
fn kline_panel_overrides_copy() {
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
