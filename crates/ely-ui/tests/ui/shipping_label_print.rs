//! 0693 ShippingLabelPrint: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{ShippingLabelPrintEvent, shipping_label_print};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_label_print().services(vec!["GROUND".into(), "AIR".into()]).tracking("PN0042").on_print(move |e: &ShippingLabelPrintEvent| { let ShippingLabelPrintEvent::Print(s, w) = e; said.set(format!("label {s} {w}").into()) })))
}

#[test]
fn shipping_label_print_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AIR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PRINT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:label 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:label 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_PREVIEW".into(), "QV0S0".into()), ("LB_PRINT".into(), "QV1S0".into()), ("LB_SERVICE".into(), "QV2S0".into()), ("LB_TRACKING".into(), "QV3S0".into()), ("LB_UNITS".into(), "QV4S0 | QV4S1".into()), ("LB_WEIGHT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_label_print().services(vec!["GROUND".into(), "AIR".into()]).tracking("PN0042").on_print(move |e: &ShippingLabelPrintEvent| { let ShippingLabelPrintEvent::Print(s, w) = e; said.set(format!("label {s} {w}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_label_print().services(vec!["GROUND".into(), "AIR".into()]).tracking("PN0042").on_print(move |e: &ShippingLabelPrintEvent| { let ShippingLabelPrintEvent::Print(s, w) = e; said.set(format!("label {s} {w}").into()) })))
}

#[test]
fn shipping_label_print_overrides_copy() {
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
