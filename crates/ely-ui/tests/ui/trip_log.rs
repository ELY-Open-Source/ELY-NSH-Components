//! 1721 TripLog: generated from compose; renders and answers its checks.

use ely_nsh_car::{trip_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_log().trips(vec!["Home to Office".into()]).times(vec!["08:12".into()]))))
}

#[test]
fn trip_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/home to office/i").unwrap(), "missing {}; on screen: {:?}", "text:/home to office/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TL_DOWN".into(), "QV0S0".into()), ("TL_KEYS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("TL_LABEL".into(), "QV2S0".into()), ("TL_LATEST".into(), "QV3S0".into()), ("TL_SORT".into(), "QV4S0".into()), ("TL_UP".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_log().trips(vec!["Home to Office".into()]).times(vec!["08:12".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_log().trips(vec!["Home to Office".into()]).times(vec!["08:12".into()]))))
}

#[test]
fn trip_log_overrides_copy() {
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
