//! 0715 FreightQuoteForm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{freight_quote_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_quote_form().quote(812.4).currency("EUR").on_request(move |v: &Vec<String>| said.set(format!("request {}", v[3]).into()))))
}

#[test]
fn freight_quote_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated freight 812.40 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Estimated freight 812.40 EUR", app.screen().texts());
    app.press("text:CALCULATE QUOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request 100.0").unwrap(), "missing {}; on screen: {:?}", "text:said:request 100.0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FQ_DEST".into(), "QV0S0".into()), ("FQ_DEST_HINT".into(), "QV1S0".into()), ("FQ_HINT".into(), "QV2S0".into()), ("FQ_MODE".into(), "QV3S0".into()), ("FQ_MODES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("FQ_ORIGIN".into(), "QV5S0".into()), ("FQ_ORIGIN_HINT".into(), "QV6S0".into()), ("FQ_QUOTE".into(), "QV7S0".into()), ("FQ_SUBMIT".into(), "QV8S0".into()), ("FQ_TITLE".into(), "QV9S0".into()), ("FQ_UNITS".into(), "QV10S0 | QV10S1".into()), ("FQ_WEIGHT".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_quote_form().quote(812.4).currency("EUR").on_request(move |v: &Vec<String>| said.set(format!("request {}", v[3]).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_quote_form().quote(812.4).currency("EUR").on_request(move |v: &Vec<String>| said.set(format!("request {}", v[3]).into()))))
}

#[test]
fn freight_quote_form_overrides_copy() {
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
