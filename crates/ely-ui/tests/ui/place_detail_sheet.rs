//! 1811 PlaceDetailSheet: generated from compose; renders and answers its checks.

use ely_nsh_travel::{place_detail_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(place_detail_sheet().open(true).name("Fábrica Coffee").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn place_detail_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 2").unwrap(), "missing {}; on screen: {:?}", "text:said:key 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PD_ACTIONS".into(), "QV0S0".into()), ("PD_CLOSE".into(), "QV1S0".into()), ("PD_GRABBER".into(), "QV2S0".into()), ("PD_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("PD_TABS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("PD_TABS_LABEL".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(place_detail_sheet().open(true).name("Fábrica Coffee").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(place_detail_sheet().open(true).name("Fábrica Coffee").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn place_detail_sheet_overrides_copy() {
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
