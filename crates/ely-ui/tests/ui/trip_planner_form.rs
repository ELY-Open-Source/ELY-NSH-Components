//! 1766 TripPlannerForm: generated from compose; renders and answers its checks.

use ely_nsh_travel::{trip_planner_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_planner_form().from("Kings Cross").to("Airport").on_plan(move |v: &String| said.set(format!("plan {v}").into())))))
}

#[test]
fn trip_planner_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Swap start and end/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PLAN ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:plan Airport > Kings Cross").unwrap(), "missing {}; on screen: {:?}", "text:said:plan Airport > Kings Cross", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_FROM".into(), "QV0S0".into()), ("TF_FROM_HINT".into(), "QV1S0".into()), ("TF_MODES".into(), "QV2S0".into()), ("TF_MODE_LIST".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("TF_PLAN".into(), "QV4S0".into()), ("TF_RESET".into(), "QV5S0".into()), ("TF_SWAP".into(), "QV6S0".into()), ("TF_TIME".into(), "QV7S0".into()), ("TF_TITLE".into(), "QV8S0".into()), ("TF_TO".into(), "QV9S0".into()), ("TF_TO_HINT".into(), "QV10S0".into()), ("TF_WHEN".into(), "QV11S0".into()), ("TF_WHENS".into(), "QV12S0 | QV12S1 | QV12S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_planner_form().from("Kings Cross").to("Airport").on_plan(move |v: &String| said.set(format!("plan {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_planner_form().from("Kings Cross").to("Airport").on_plan(move |v: &String| said.set(format!("plan {v}").into())))))
}

#[test]
fn trip_planner_form_overrides_copy() {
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
