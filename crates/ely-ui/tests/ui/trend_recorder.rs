//! 2194 TrendRecorder: generated from compose; renders and answers its checks.

use ely_nsh_industry::{trend_recorder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trend_recorder().tags(vec!["TI-1".into()]).values(vec![vec![60.0, 62.0, 61.0]]).ticks(vec!["10:00".into(), "10:05".into(), "10:10".into()]).unit("°C").on_hold(move |v: &bool| said.set(format!("hold {v}").into())))))
}

#[test]
fn trend_recorder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HOLD TRACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hold true").unwrap(), "missing {}; on screen: {:?}", "text:said:hold true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_HIDDEN".into(), "QV0S0".into()), ("TR_HOLD".into(), "QV1S0".into()), ("TR_LEGEND".into(), "QV2S0".into()), ("TR_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trend_recorder().tags(vec!["TI-1".into()]).values(vec![vec![60.0, 62.0, 61.0]]).ticks(vec!["10:00".into(), "10:05".into(), "10:10".into()]).unit("°C").on_hold(move |v: &bool| said.set(format!("hold {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trend_recorder().tags(vec!["TI-1".into()]).values(vec![vec![60.0, 62.0, 61.0]]).ticks(vec!["10:00".into(), "10:05".into(), "10:10".into()]).unit("°C").on_hold(move |v: &bool| said.set(format!("hold {v}").into())))))
}

#[test]
fn trend_recorder_overrides_copy() {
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
