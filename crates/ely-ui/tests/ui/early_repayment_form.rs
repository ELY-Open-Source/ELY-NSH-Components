//! 0558 EarlyRepaymentForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{early_repayment_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(early_repayment_form().balance(10000.0).rate(6.0).months(24).penalty(1.0)))
}

#[test]
fn early_repayment_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EXTRA PRINCIPAL").unwrap(), "missing {}; on screen: {:?}", "text:EXTRA PRINCIPAL", app.screen().texts());
    assert!(app.screen().matches("text:10000.00").unwrap(), "missing {}; on screen: {:?}", "text:10000.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EP_CHOICE".into(), "QV0S0".into()), ("EP_CHOICES".into(), "QV1S0 | QV1S1".into()), ("EP_CHOICE_HINTS".into(), "QV2S0 | QV2S1".into()), ("EP_EFFECT".into(), "QV3S0".into()), ("EP_EFFECT_NAMES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("EP_EXTRA".into(), "QV5S0".into()), ("EP_EXTRA_VALUE".into(), "QV6S0 {value}".into()), ("EP_NOTE".into(), "QV7S0".into()), ("EP_NOTE_BODY".into(), "QV8S0".into()), ("EP_PAY".into(), "QV9S0".into()), ("EP_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(early_repayment_form().balance(10000.0).rate(6.0).months(24).penalty(1.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(early_repayment_form().balance(10000.0).rate(6.0).months(24).penalty(1.0)))
}

#[test]
fn early_repayment_form_overrides_copy() {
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
