//! 1732 FareEstimate: generated from compose; renders and answers its checks.

use ely_nsh_travel::{fare_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_estimate().low(12.0).high(18.0).parts(vec!["Base fare".into()]).amounts(vec!["£4.00".into()]))))
}

#[test]
fn fare_estimate_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/base fare/i").unwrap(), "missing {}; on screen: {:?}", "text:/base fare/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FE_CURRENCY".into(), "QV0S0".into()), ("FE_NOTE".into(), "QV1S0".into()), ("FE_PARTS".into(), "QV2S0".into()), ("FE_RANGE".into(), "QV3S0 {low} {high}".into()), ("FE_READ".into(), "QV4S0".into()), ("FE_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_estimate().low(12.0).high(18.0).parts(vec!["Base fare".into()]).amounts(vec!["£4.00".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_estimate().low(12.0).high(18.0).parts(vec!["Base fare".into()]).amounts(vec!["£4.00".into()]))))
}

#[test]
fn fare_estimate_overrides_copy() {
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
