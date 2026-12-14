//! 0525 MinimumPaymentCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{minimum_payment_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(minimum_payment_card().minimum(35.0).statement(812.4).currency("USD").on_pay(move |v: &f64| said.set(format!("pay {v:.2}").into())))))
}

#[test]
fn minimum_payment_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 35.00").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 35.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MP_AMOUNT".into(), "QV0S0".into()), ("MP_CHOICES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("MP_DUE".into(), "QV2S0".into()), ("MP_OTHER".into(), "QV3S0".into()), ("MP_OVERDUE".into(), "QV4S0".into()), ("MP_PAY".into(), "QV5S0".into()), ("MP_UNITS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(minimum_payment_card().minimum(35.0).statement(812.4).currency("USD").on_pay(move |v: &f64| said.set(format!("pay {v:.2}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(minimum_payment_card().minimum(35.0).statement(812.4).currency("USD").on_pay(move |v: &f64| said.set(format!("pay {v:.2}").into())))))
}

#[test]
fn minimum_payment_card_overrides_copy() {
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
