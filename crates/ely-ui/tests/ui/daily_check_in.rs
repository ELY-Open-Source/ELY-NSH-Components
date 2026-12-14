//! 0681 DailyCheckIn: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{daily_check_in};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(daily_check_in().streak(2).points(vec![5, 5, 10, 10, 15, 15, 50]).on_check_in(move || said.set("in".into()))))
}

#[test]
fn daily_check_in_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK IN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:in").unwrap(), "missing {}; on screen: {:?}", "text:said:in", app.screen().texts());
    assert!(app.screen().matches("text:CHECKED IN").unwrap(), "missing {}; on screen: {:?}", "text:CHECKED IN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DC_CHECK".into(), "QV0S0".into()), ("DC_DAYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("DC_DONE".into(), "QV2S0".into()), ("DC_IN".into(), "QV3S0".into()), ("DC_OUT".into(), "QV4S0".into()), ("DC_POINTS".into(), "QV5S0 {n}".into()), ("DC_STREAK".into(), "QV6S0".into()), ("DC_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(daily_check_in().streak(2).points(vec![5, 5, 10, 10, 15, 15, 50]).on_check_in(move || said.set("in".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(daily_check_in().streak(2).points(vec![5, 5, 10, 10, 15, 15, 50]).on_check_in(move || said.set("in".into()))))
}

#[test]
fn daily_check_in_overrides_copy() {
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
