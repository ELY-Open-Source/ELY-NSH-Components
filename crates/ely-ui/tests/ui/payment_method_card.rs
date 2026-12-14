//! 1108 PaymentMethodCard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{payment_method_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(payment_method_card().brand("VISA").last4("4242").expiry("08/28").on_remove(move || said.set("remove".into())))))
}

#[test]
fn payment_method_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/4242/").unwrap(), "missing {}; on screen: {:?}", "text:/4242/", app.screen().texts());
    app.press("text:REPLACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:UPDATE CARD").unwrap(), "missing {}; on screen: {:?}", "text:UPDATE CARD", app.screen().texts());
    app.press("text:REMOVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PY_DEFAULT".into(), "QV0S0".into()), ("PY_ERRORS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PY_EXPIRES".into(), "QV2S0 {date}".into()), ("PY_FIELDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("PY_NEW".into(), "QV4S0".into()), ("PY_NUMBER".into(), "QV5S0".into()), ("PY_REMOVE".into(), "QV6S0".into()), ("PY_REPLACE".into(), "QV7S0".into()), ("PY_SAVE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(payment_method_card().brand("VISA").last4("4242").expiry("08/28").on_remove(move || said.set("remove".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(payment_method_card().brand("VISA").last4("4242").expiry("08/28").on_remove(move || said.set("remove".into())))))
}

#[test]
fn payment_method_card_overrides_copy() {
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
