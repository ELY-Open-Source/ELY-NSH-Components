//! 0497 TransferReview: generated from compose; renders and answers its checks.

use ely_nsh_banking::{transfer_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_review().amount("$120.00").on_edit(move || said.set("edit".into()))))
}

#[test]
fn transfer_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$120.00").unwrap(), "missing {}; on screen: {:?}", "text:$120.00", app.screen().texts());
    app.press("text:EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_AMOUNT".into(), "QV0S0".into()), ("TR_EDIT".into(), "QV1S0".into()), ("TR_HOLD".into(), "QV2S0".into()), ("TR_TERMS".into(), "QV3S0".into()), ("TR_TERM_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("TR_TITLE".into(), "QV5S0".into()), ("TR_WARN".into(), "QV6S0".into()), ("TR_WARN_BODY".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_review().amount("$120.00").on_edit(move || said.set("edit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_review().amount("$120.00").on_edit(move || said.set("edit".into()))))
}

#[test]
fn transfer_review_overrides_copy() {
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
