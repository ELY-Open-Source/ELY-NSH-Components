//! 2262 AlarmBanner: generated from compose; renders and answers its checks.

use ely_nsh_industry::{alarm_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_banner().message("TI-201 high temperature").count(3).on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn alarm_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/TI-201 high temperature/").unwrap(), "missing {}; on screen: {:?}", "text:/TI-201 high temperature/", app.screen().texts());
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AN_ACK".into(), "QV0S0".into()), ("AN_CLEAR".into(), "QV1S0".into()), ("AN_LAMP".into(), "QV2S0".into()), ("AN_MESSAGE".into(), "QV3S0 {n} {message}".into()), ("AN_SILENCE".into(), "QV4S0".into()), ("AN_STANDING".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_banner().message("TI-201 high temperature").count(3).on_acknowledge(move || said.set("ack".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_banner().message("TI-201 high temperature").count(3).on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn alarm_banner_overrides_copy() {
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
