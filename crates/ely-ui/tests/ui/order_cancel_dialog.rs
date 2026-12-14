//! 0661 OrderCancelDialog: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{order_cancel_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_cancel_dialog().open(true).order("NS-1").on_close(move || said.set("close".into()))))
}

#[test]
fn order_cancel_dialog_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ORDERED BY MISTAKE").unwrap(), "missing {}; on screen: {:?}", "text:ORDERED BY MISTAKE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_ACTION".into(), "QV0S0".into()), ("CC_CONFIRM".into(), "QV1S0".into()), ("CC_DONE".into(), "QV2S0".into()), ("CC_KEEP".into(), "QV3S0".into()), ("CC_PROMPT".into(), "QV4S0".into()), ("CC_REASON".into(), "QV5S0".into()), ("CC_REASONS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("CC_REFUND".into(), "QV7S0".into()), ("CC_TITLE".into(), "QV8S0 {order}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_cancel_dialog().open(true).order("NS-1").on_close(move || said.set("close".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_cancel_dialog().open(true).order("NS-1").on_close(move || said.set("close".into()))))
}

#[test]
fn order_cancel_dialog_overrides_copy() {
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
