//! 1837 TravelInsurance: generated from compose; renders and answers its checks.

use ely_nsh_travel::{travel_insurance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_insurance().policy("Atlas Travel Cover").on_claim(move || said.set("claim".into())))))
}

#[test]
fn travel_insurance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim").unwrap(), "missing {}; on screen: {:?}", "text:said:claim", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IN_CLAIM".into(), "QV0S0".into()), ("IN_COLUMNS".into(), "QV1S0 | QV1S1".into()), ("IN_COVER".into(), "QV2S0".into()), ("IN_EMPTY".into(), "QV3S0".into()), ("IN_HELP".into(), "QV4S0".into()), ("IN_HELP_BODY".into(), "QV5S0".into()), ("IN_SORT".into(), "QV6S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_insurance().policy("Atlas Travel Cover").on_claim(move || said.set("claim".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_insurance().policy("Atlas Travel Cover").on_claim(move || said.set("claim".into())))))
}

#[test]
fn travel_insurance_overrides_copy() {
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
