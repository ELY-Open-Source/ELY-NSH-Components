//! 1755 FareCalculator: generated from compose; renders and answers its checks.

use ely_nsh_travel::{fare_calculator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_calculator().zones(vec!["1".into(), "2".into(), "3".into()]).to(2).base(2.0).per_zone(1.0).on_change(move |v: &f64| said.set(format!("fare {v}").into())))))
}

#[test]
fn fare_calculator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHILD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fare 2").unwrap(), "missing {}; on screen: {:?}", "text:said:fare 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FC_CURRENCY".into(), "QV0S0".into()), ("FC_ENDS".into(), "QV1S0 | QV1S1".into()), ("FC_FARE".into(), "QV2S0".into()), ("FC_RIDER".into(), "QV3S0".into()), ("FC_RIDERS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("FC_ZONES".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_calculator().zones(vec!["1".into(), "2".into(), "3".into()]).to(2).base(2.0).per_zone(1.0).on_change(move |v: &f64| said.set(format!("fare {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_calculator().zones(vec!["1".into(), "2".into(), "3".into()]).to(2).base(2.0).per_zone(1.0).on_change(move |v: &f64| said.set(format!("fare {v}").into())))))
}

#[test]
fn fare_calculator_overrides_copy() {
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
