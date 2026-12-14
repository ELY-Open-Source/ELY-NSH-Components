//! 2009 RadioStationCard: generated from compose; renders and answers its checks.

use ely_nsh_media::{radio_station_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(radio_station_card().frequency("98.4").band("FM").on_play(move |v: &bool| said.set(format!("on {v}").into())))))
}

#[test]
fn radio_station_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Radio power").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on true").unwrap(), "missing {}; on screen: {:?}", "text:said:on true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_FREQUENCY".into(), "QV0S0".into()), ("RS_NOW".into(), "QV1S0".into()), ("RS_OFF".into(), "QV2S0".into()), ("RS_ON".into(), "QV3S0".into()), ("RS_POWER".into(), "QV4S0".into()), ("RS_SIGNAL".into(), "QV5S0".into()), ("RS_SIGNAL_WORDS".into(), "QV6S0 | QV6S1 {bars} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(radio_station_card().frequency("98.4").band("FM").on_play(move |v: &bool| said.set(format!("on {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(radio_station_card().frequency("98.4").band("FM").on_play(move |v: &bool| said.set(format!("on {v}").into())))))
}

#[test]
fn radio_station_card_overrides_copy() {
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
