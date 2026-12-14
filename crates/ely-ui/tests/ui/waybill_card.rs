//! 0704 WaybillCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{waybill_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waybill_card().number("1Z999AA1").carrier("NORDPOST").details(vec!["OSLO".into(), "BERGEN".into(), "EXPRESS".into()]).status("IN TRANSIT").on_track(move || said.set("track".into()))))
}

#[test]
fn waybill_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BERGEN").unwrap(), "missing {}; on screen: {:?}", "text:BERGEN", app.screen().texts());
    app.press("text:TRACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track").unwrap(), "missing {}; on screen: {:?}", "text:said:track", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WB_BARS".into(), "QV0S0".into()), ("WB_ROUTE".into(), "QV1S0".into()), ("WB_STATUS".into(), "QV2S0 {status}".into()), ("WB_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("WB_TRACK".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waybill_card().number("1Z999AA1").carrier("NORDPOST").details(vec!["OSLO".into(), "BERGEN".into(), "EXPRESS".into()]).status("IN TRANSIT").on_track(move || said.set("track".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waybill_card().number("1Z999AA1").carrier("NORDPOST").details(vec!["OSLO".into(), "BERGEN".into(), "EXPRESS".into()]).status("IN TRANSIT").on_track(move || said.set("track".into()))))
}

#[test]
fn waybill_card_overrides_copy() {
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
