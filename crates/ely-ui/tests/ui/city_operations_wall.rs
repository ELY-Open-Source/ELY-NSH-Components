//! 2432 CityOperationsWall: generated from compose; renders and answers its checks.

use ely_nsh_gov::{city_operations_wall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_operations_wall().items(vec!["Open cases".into()]).values(vec!["128".into()]).trend(vec![4.0, 9.0]).hours(vec!["08".into(), "09".into()]).alerts(vec!["WARN: Water main pressure low".into()]))))
}

#[test]
fn city_operations_wall_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^128$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^128$/i", app.screen().texts());
    assert!(app.screen().matches("text:/Water main pressure low/i").unwrap(), "missing {}; on screen: {:?}", "text:/Water main pressure low/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_ALERTS".into(), "QV0S0".into()), ("CO_FILTER".into(), "QV1S0".into()), ("CO_FOLLOW".into(), "QV2S0".into()), ("CO_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CO_META".into(), "QV4S0".into()), ("CO_PAUSED".into(), "QV5S0".into()), ("CO_READINGS".into(), "QV6S0".into()), ("CO_SERIES".into(), "QV7S0".into()), ("CO_TITLE".into(), "QV8S0".into()), ("CO_TREND".into(), "QV9S0".into()), ("CO_UNIT".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_operations_wall().items(vec!["Open cases".into()]).values(vec!["128".into()]).trend(vec![4.0, 9.0]).hours(vec!["08".into(), "09".into()]).alerts(vec!["WARN: Water main pressure low".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_operations_wall().items(vec!["Open cases".into()]).values(vec!["128".into()]).trend(vec![4.0, 9.0]).hours(vec!["08".into(), "09".into()]).alerts(vec!["WARN: Water main pressure low".into()]))))
}

#[test]
fn city_operations_wall_overrides_copy() {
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
