//! 1568 TemperatureMap: generated from compose; renders and answers its checks.

use ely_nsh_home::{temperature_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(temperature_map().rooms(vec!["Kitchen".into(), "Office".into(), "Bedroom".into()]).values(vec![vec![21.0, 19.0, 18.0], vec![20.0, 20.0, 18.0]]))))
}

#[test]
fn temperature_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NOW").unwrap(), "missing {}; on screen: {:?}", "text:NOW", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TM_HIDDEN".into(), "QV0S0".into()), ("TM_LABEL".into(), "QV1S0".into()), ("TM_LEGEND".into(), "QV2S0".into()), ("TM_SERIES".into(), "QV3S0 | QV3S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(temperature_map().rooms(vec!["Kitchen".into(), "Office".into(), "Bedroom".into()]).values(vec![vec![21.0, 19.0, 18.0], vec![20.0, 20.0, 18.0]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(temperature_map().rooms(vec!["Kitchen".into(), "Office".into(), "Bedroom".into()]).values(vec![vec![21.0, 19.0, 18.0], vec![20.0, 20.0, 18.0]]))))
}

#[test]
fn temperature_map_overrides_copy() {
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
