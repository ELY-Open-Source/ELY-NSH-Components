//! 2197 StationCard: generated from compose; renders and answers its checks.

use ely_nsh_industry::{station_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(station_card().name("Weld 2").operator("R. Ortiz").parts(214).cycle(40.0).running(true).on_open(move || said.set("open".into())))))
}

#[test]
fn station_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Weld 2/i").unwrap(), "missing {}; on screen: {:?}", "text:/Weld 2/i", app.screen().texts());
    app.press("text:INSPECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_CYCLE".into(), "QV0S0".into()), ("SC_CYCLE_DONE".into(), "QV1S0 {value}".into()), ("SC_OPEN".into(), "QV2S0".into()), ("SC_PARTS".into(), "QV3S0".into()), ("SC_RUNNING".into(), "QV4S0".into()), ("SC_STATE".into(), "QV5S0".into()), ("SC_STOPPED".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(station_card().name("Weld 2").operator("R. Ortiz").parts(214).cycle(40.0).running(true).on_open(move || said.set("open".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(station_card().name("Weld 2").operator("R. Ortiz").parts(214).cycle(40.0).running(true).on_open(move || said.set("open".into())))))
}

#[test]
fn station_card_overrides_copy() {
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
