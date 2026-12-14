//! 0634 ShippingAddressForm: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{shipping_address_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_address_form().countries(vec!["NORWAY".into()]).value(vec!["1 PIER".into(), "OSLO".into(), "".into(), "0150".into(), "NORWAY".into()]).on_submit(move |v: &Vec<String>| said.set(format!("ship {}", v.len()).into()))))
}

#[test]
fn shipping_address_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE ADDRESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ship 7").unwrap(), "missing {}; on screen: {:?}", "text:said:ship 7", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_ADDRESS".into(), "QV0S0".into()), ("SA_KEEP".into(), "QV1S0".into()), ("SA_LABELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4".into()), ("SA_PHONE".into(), "QV3S0".into()), ("SA_PHONE_HINT".into(), "QV4S0".into()), ("SA_RESET".into(), "QV5S0".into()), ("SA_SUBMIT".into(), "QV6S0".into()), ("SA_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_address_form().countries(vec!["NORWAY".into()]).value(vec!["1 PIER".into(), "OSLO".into(), "".into(), "0150".into(), "NORWAY".into()]).on_submit(move |v: &Vec<String>| said.set(format!("ship {}", v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_address_form().countries(vec!["NORWAY".into()]).value(vec!["1 PIER".into(), "OSLO".into(), "".into(), "0150".into(), "NORWAY".into()]).on_submit(move |v: &Vec<String>| said.set(format!("ship {}", v.len()).into()))))
}

#[test]
fn shipping_address_form_overrides_copy() {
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
