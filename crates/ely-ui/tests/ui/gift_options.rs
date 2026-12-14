//! 0637 GiftOptions: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{gift_options};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_options().wraps(vec!["KRAFT".into(), "LINEN".into()]).max(200).on_change(move |v: &Vec<String>| said.set(format!("gift {}", v[0]).into()))))
}

#[test]
fn gift_options_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:This order is a gift").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gift true").unwrap(), "missing {}; on screen: {:?}", "text:said:gift true", app.screen().texts());
    assert!(app.screen().matches("text:LINEN").unwrap(), "missing {}; on screen: {:?}", "text:LINEN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GO_HIDE".into(), "QV0S0".into()), ("GO_MESSAGE".into(), "QV1S0".into()), ("GO_MESSAGE_HINT".into(), "QV2S0".into()), ("GO_OFF".into(), "QV3S0".into()), ("GO_ON".into(), "QV4S0".into()), ("GO_SWITCH".into(), "QV5S0".into()), ("GO_SWITCH_HINT".into(), "QV6S0".into()), ("GO_TITLE".into(), "QV7S0".into()), ("GO_WRAP".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_options().wraps(vec!["KRAFT".into(), "LINEN".into()]).max(200).on_change(move |v: &Vec<String>| said.set(format!("gift {}", v[0]).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_options().wraps(vec!["KRAFT".into(), "LINEN".into()]).max(200).on_change(move |v: &Vec<String>| said.set(format!("gift {}", v[0]).into()))))
}

#[test]
fn gift_options_overrides_copy() {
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
