//! 0774 DetentionTimer: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{detention_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(detention_timer().minutes(180.0).free(120.0).rate(60.0).currency("EUR").on_bill(move |c: &f64| said.set(format!("bill {c}").into()))))
}

#[test]
fn detention_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Accrued fee 60.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Accrued fee 60.00 EUR", app.screen().texts());
    app.press("text:LOG DETENTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bill 60").unwrap(), "missing {}; on screen: {:?}", "text:said:bill 60", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DT_BILL".into(), "QV0S0".into()), ("DT_BILLING".into(), "QV1S0".into()), ("DT_CHARGE".into(), "QV2S0".into()), ("DT_FORMAT".into(), "QV3S0 {value}".into()), ("DT_FREE".into(), "QV4S0".into()), ("DT_OFF".into(), "QV5S0".into()), ("DT_ON".into(), "QV6S0".into()), ("DT_ON_SITE".into(), "QV7S0".into()), ("DT_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(detention_timer().minutes(180.0).free(120.0).rate(60.0).currency("EUR").on_bill(move |c: &f64| said.set(format!("bill {c}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(detention_timer().minutes(180.0).free(120.0).rate(60.0).currency("EUR").on_bill(move |c: &f64| said.set(format!("bill {c}").into()))))
}

#[test]
fn detention_timer_overrides_copy() {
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
