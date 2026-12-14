//! 0552 LoanOfferCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{loan_offer_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_offer_card().apr("6.49").lender("NORD BANK").on_accept(move || said.set("accept".into()))))
}

#[test]
fn loan_offer_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NORD BANK").unwrap(), "missing {}; on screen: {:?}", "text:NORD BANK", app.screen().texts());
    app.press("text:ACCEPT OFFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:accept").unwrap(), "missing {}; on screen: {:?}", "text:said:accept", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LO_ACCEPT".into(), "QV0S0".into()), ("LO_APR".into(), "QV1S0".into()), ("LO_APR_UNIT".into(), "QV2S0".into()), ("LO_DETAILS".into(), "QV3S0".into()), ("LO_OFFER".into(), "QV4S0".into()), ("LO_STAMP".into(), "QV5S0".into()), ("LO_TERMS".into(), "QV6S0".into()), ("LO_TERM_NAMES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_offer_card().apr("6.49").lender("NORD BANK").on_accept(move || said.set("accept".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_offer_card().apr("6.49").lender("NORD BANK").on_accept(move || said.set("accept".into()))))
}

#[test]
fn loan_offer_card_overrides_copy() {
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
