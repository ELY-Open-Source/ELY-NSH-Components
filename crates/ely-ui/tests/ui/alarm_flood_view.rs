//! 2266 AlarmFloodView: generated from compose; renders and answers its checks.

use ely_nsh_industry::{alarm_flood_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_flood_view().ticks(vec!["10:00".into(), "10:10".into()]).rates(vec![4.0, 22.0]).threshold(10.0).sources(vec!["LS-12".into()]).counts(vec!["9".into()]))))
}

#[test]
fn alarm_flood_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Alarm flood Active/").unwrap(), "missing {}; on screen: {:?}", "label:/Alarm flood Active/", app.screen().texts());
    assert!(app.screen().matches("text:LS-12").unwrap(), "missing {}; on screen: {:?}", "text:LS-12", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AF_EMPTY".into(), "QV0S0".into()), ("AF_FLOOD".into(), "QV1S0".into()), ("AF_OFF".into(), "QV2S0".into()), ("AF_ON".into(), "QV3S0".into()), ("AF_SERIES".into(), "QV4S0 | QV4S1".into()), ("AF_SOURCES".into(), "QV5S0".into()), ("AF_TITLE".into(), "QV6S0".into()), ("AF_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_flood_view().ticks(vec!["10:00".into(), "10:10".into()]).rates(vec![4.0, 22.0]).threshold(10.0).sources(vec!["LS-12".into()]).counts(vec!["9".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_flood_view().ticks(vec!["10:00".into(), "10:10".into()]).rates(vec![4.0, 22.0]).threshold(10.0).sources(vec!["LS-12".into()]).counts(vec!["9".into()]))))
}

#[test]
fn alarm_flood_view_overrides_copy() {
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
