//! 0524 CreditCardStatement: generated from compose; renders and answers its checks.

use ely_nsh_banking::{credit_card_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_card_statement().figures(vec!["$812.40".into()]).on_pay(move || said.set("pay".into()))))
}

#[test]
fn credit_card_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$812.40").unwrap(), "missing {}; on screen: {:?}", "text:$812.40", app.screen().texts());
    app.press("text:PAY STATEMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_CHARGES".into(), "QV0S0".into()), ("CS_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CS_EMPTY".into(), "QV2S0".into()), ("CS_FIGURES".into(), "QV3S0".into()), ("CS_FIGURE_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("CS_PAY".into(), "QV5S0".into()), ("CS_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_card_statement().figures(vec!["$812.40".into()]).on_pay(move || said.set("pay".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_card_statement().figures(vec!["$812.40".into()]).on_pay(move || said.set("pay".into()))))
}

#[test]
fn credit_card_statement_overrides_copy() {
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
