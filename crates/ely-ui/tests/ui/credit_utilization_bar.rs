//! 0527 CreditUtilizationBar: generated from compose; renders and answers its checks.

use ely_nsh_banking::{credit_utilization_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_utilization_bar().used(450.0).limit(1000.0).advised(30.0).currency("USD")))
}

#[test]
fn credit_utilization_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:High use Above 30%").unwrap(), "missing {}; on screen: {:?}", "label:High use Above 30%", app.screen().texts());
    assert!(app.screen().matches("text:550.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:550.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CU_FIGURES".into(), "QV0S0".into()), ("CU_FIGURE_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CU_HIGH".into(), "QV2S0".into()), ("CU_HIGH_OFF".into(), "QV3S0".into()), ("CU_HIGH_ON".into(), "QV4S0".into()), ("CU_SHARE".into(), "QV5S0 {value}".into()), ("CU_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_utilization_bar().used(450.0).limit(1000.0).advised(30.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_utilization_bar().used(450.0).limit(1000.0).advised(30.0).currency("USD")))
}

#[test]
fn credit_utilization_bar_overrides_copy() {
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
