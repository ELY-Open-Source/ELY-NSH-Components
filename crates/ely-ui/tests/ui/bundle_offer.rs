//! 0602 BundleOffer: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{bundle_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_offer().items(vec!["LAMP".into(), "BULB".into()]).prices(vec![80.0, 20.0]).discount(0.1).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("add {}", v.len()).into()))))
}

#[test]
fn bundle_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Bundle total 90.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Bundle total 90.00 USD", app.screen().texts());
    app.press("text:BULB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Bundle total 80.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Bundle total 80.00 USD", app.screen().texts());
    app.press("text:ADD BUNDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BO_ADD".into(), "QV0S0".into()), ("BO_PICK".into(), "QV1S0".into()), ("BO_SAVE".into(), "QV2S0 {amount}".into()), ("BO_TITLE".into(), "QV3S0".into()), ("BO_TOTAL".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_offer().items(vec!["LAMP".into(), "BULB".into()]).prices(vec![80.0, 20.0]).discount(0.1).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("add {}", v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_offer().items(vec!["LAMP".into(), "BULB".into()]).prices(vec![80.0, 20.0]).discount(0.1).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("add {}", v.len()).into()))))
}

#[test]
fn bundle_offer_overrides_copy() {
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
