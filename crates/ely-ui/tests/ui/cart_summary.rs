//! 0630 CartSummary: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{cart_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_summary().amounts(vec![100.0, 10.0, 5.0, 8.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[test]
fn cart_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total 103.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total 103.00 USD", app.screen().texts());
    app.press("text:PROCEED TO CHECKOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:checkout").unwrap(), "missing {}; on screen: {:?}", "text:said:checkout", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_BREAKDOWN".into(), "QV0S0".into()), ("CS_CHECKOUT".into(), "QV1S0".into()), ("CS_TERMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("CS_TITLE".into(), "QV3S0".into()), ("CS_TOTAL".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_summary().amounts(vec![100.0, 10.0, 5.0, 8.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_summary().amounts(vec![100.0, 10.0, 5.0, 8.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[test]
fn cart_summary_overrides_copy() {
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
