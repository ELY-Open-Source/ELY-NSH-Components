//! 0457 FundTransferForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{fund_transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fund_transfer_form().banks(vec!["CHASE ••21".into()]).available(500.0)))
}

#[test]
fn fund_transfer_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:500.00").unwrap(), "missing {}; on screen: {:?}", "text:500.00", app.screen().texts());
    assert!(app.screen().matches("text:Select a linked bank account.").unwrap(), "missing {}; on screen: {:?}", "text:Select a linked bank account.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FT_AMOUNT".into(), "QV0S0".into()), ("FT_ARRIVAL".into(), "QV1S0 | QV1S1".into()), ("FT_BANK".into(), "QV2S0".into()), ("FT_DIRECTION".into(), "QV3S0".into()), ("FT_DIRECTIONS".into(), "QV4S0 | QV4S1".into()), ("FT_FREE".into(), "QV5S0".into()), ("FT_OVER".into(), "QV6S0".into()), ("FT_PICK".into(), "QV7S0".into()), ("FT_SEND".into(), "QV8S0".into()), ("FT_TERMS".into(), "QV9S0".into()), ("FT_TERM_NAMES".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("FT_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fund_transfer_form().banks(vec!["CHASE ••21".into()]).available(500.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fund_transfer_form().banks(vec!["CHASE ••21".into()]).available(500.0)))
}

#[test]
fn fund_transfer_form_overrides_copy() {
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
