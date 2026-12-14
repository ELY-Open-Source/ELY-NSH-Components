//! 0792 DriverEarnings: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{driver_earnings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_earnings().today("1 240 NOK").split(vec!["980".into(), "160".into(), "100".into()]).on_cash_out(move || said.set("cash".into()))))
}

#[test]
fn driver_earnings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1 240 NOK").unwrap(), "missing {}; on screen: {:?}", "text:1 240 NOK", app.screen().texts());
    app.press("text:CASH OUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cash").unwrap(), "missing {}; on screen: {:?}", "text:said:cash", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DE_CASH_OUT".into(), "QV0S0".into()), ("DE_DAYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("DE_DOWN".into(), "QV2S0 {delta}".into()), ("DE_SERIES".into(), "QV3S0".into()), ("DE_SPLIT".into(), "QV4S0".into()), ("DE_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("DE_TODAY".into(), "QV6S0".into()), ("DE_UP".into(), "QV7S0 {delta}".into()), ("DE_WEEK".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_earnings().today("1 240 NOK").split(vec!["980".into(), "160".into(), "100".into()]).on_cash_out(move || said.set("cash".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_earnings().today("1 240 NOK").split(vec!["980".into(), "160".into(), "100".into()]).on_cash_out(move || said.set("cash".into()))))
}

#[test]
fn driver_earnings_overrides_copy() {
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
