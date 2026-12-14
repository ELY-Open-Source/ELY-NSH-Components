//! 0564 OverdueNotice: generated from compose; renders and answers its checks.

use ely_nsh_banking::{overdue_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(overdue_notice().days(12).amount(240.0).fee("$25").currency("USD").on_pay(move || said.set("pay".into())))))
}

#[test]
fn overdue_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Past due amount 240.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Past due amount 240.00 USD", app.screen().texts());
    app.press("text:PAY OVERDUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OD_ALERT".into(), "QV0S0".into()), ("OD_AMOUNT".into(), "QV1S0".into()), ("OD_DAYS".into(), "QV2S0".into()), ("OD_DAYS_UNIT".into(), "QV3S0".into()), ("OD_FEE".into(), "QV4S0 {fee}".into()), ("OD_PAY".into(), "QV5S0".into()), ("OD_PLAN".into(), "QV6S0".into()), ("OD_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(overdue_notice().days(12).amount(240.0).fee("$25").currency("USD").on_pay(move || said.set("pay".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(overdue_notice().days(12).amount(240.0).fee("$25").currency("USD").on_pay(move || said.set("pay".into())))))
}

#[test]
fn overdue_notice_overrides_copy() {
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
