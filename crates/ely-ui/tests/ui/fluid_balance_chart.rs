//! 0867 FluidBalanceChart: generated from compose; renders and answers its checks.

use ely_nsh_medical::{fluid_balance_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fluid_balance_chart().hours(vec!["08".into(), "09".into()]).intake(vec![200.0, 150.0]).output(vec![100.0, 50.0])))
}

#[test]
fn fluid_balance_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Intake 350 mL").unwrap(), "missing {}; on screen: {:?}", "label:Intake 350 mL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FB_CHART".into(), "QV0S0".into()), ("FB_IN".into(), "QV1S0".into()), ("FB_ML".into(), "QV2S0".into()), ("FB_NET".into(), "QV3S0".into()), ("FB_OUT".into(), "QV4S0".into()), ("FB_SERIES".into(), "QV5S0 | QV5S1".into()), ("FB_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fluid_balance_chart().hours(vec!["08".into(), "09".into()]).intake(vec![200.0, 150.0]).output(vec![100.0, 50.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fluid_balance_chart().hours(vec!["08".into(), "09".into()]).intake(vec![200.0, 150.0]).output(vec![100.0, 50.0])))
}

#[test]
fn fluid_balance_chart_overrides_copy() {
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
