//! 0550 PaymentFailureRetry: generated from compose; renders and answers its checks.

use ely_nsh_banking::{payment_failure_retry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payment_failure_retry().reason("CARD DECLINED").code("05").on_change(move || said.set("change".into()))))
}

#[test]
fn payment_failure_retry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CARD DECLINED").unwrap(), "missing {}; on screen: {:?}", "text:CARD DECLINED", app.screen().texts());
    app.press("text:CHANGE METHOD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change").unwrap(), "missing {}; on screen: {:?}", "text:said:change", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_CHANGE".into(), "QV0S0".into()), ("PF_CODE".into(), "QV1S0 {code}".into()), ("PF_FIXES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("PF_RETRY".into(), "QV3S0".into()), ("PF_TITLE".into(), "QV4S0".into()), ("PF_TRY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payment_failure_retry().reason("CARD DECLINED").code("05").on_change(move || said.set("change".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payment_failure_retry().reason("CARD DECLINED").code("05").on_change(move || said.set("change".into()))))
}

#[test]
fn payment_failure_retry_overrides_copy() {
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
