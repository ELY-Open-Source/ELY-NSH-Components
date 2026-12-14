//! 1953 ReadReceiptToggle: generated from compose; renders and answers its checks.

use ely_nsh_social::{read_receipt_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(read_receipt_toggle().checked(true).on_change(move |v: &bool| said.set(format!("receipts {v}").into())))))
}

#[test]
fn read_receipt_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Send read receipts").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:receipts false").unwrap(), "missing {}; on screen: {:?}", "text:said:receipts false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RT_LABEL".into(), "QV0S0".into()), ("RT_NOTE".into(), "QV1S0".into()), ("RT_OFF".into(), "QV2S0".into()), ("RT_ON".into(), "QV3S0".into()), ("RT_SAMPLE_IN".into(), "QV4S0".into()), ("RT_SAMPLE_OUT".into(), "QV5S0".into()), ("RT_SAMPLE_WHO".into(), "QV6S0".into()), ("RT_STATUSES".into(), "QV7S0 | QV7S1 | QV7S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(read_receipt_toggle().checked(true).on_change(move |v: &bool| said.set(format!("receipts {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(read_receipt_toggle().checked(true).on_change(move |v: &bool| said.set(format!("receipts {v}").into())))))
}

#[test]
fn read_receipt_toggle_overrides_copy() {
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
