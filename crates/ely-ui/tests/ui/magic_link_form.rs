//! 1047 MagicLinkForm: generated from compose; renders and answers its checks.

use ely_nsh_saas::{magic_link_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(magic_link_form().email("ana@nord.io").on_send(move |v: &String| said.set(format!("send {v}").into()))))
}

#[test]
fn magic_link_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send ana@nord.io").unwrap(), "missing {}; on screen: {:?}", "text:said:send ana@nord.io", app.screen().texts());
    assert!(app.screen().matches("text:Check your inbox for the sign-in link.").unwrap(), "missing {}; on screen: {:?}", "text:Check your inbox for the sign-in link.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ML_EMAIL".into(), "QV0S0".into()), ("ML_NOTE".into(), "QV1S0".into()), ("ML_PASSWORD".into(), "QV2S0".into()), ("ML_PLACEHOLDER".into(), "QV3S0".into()), ("ML_SEND".into(), "QV4S0".into()), ("ML_SENT".into(), "QV5S0".into()), ("ML_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(magic_link_form().email("ana@nord.io").on_send(move |v: &String| said.set(format!("send {v}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(magic_link_form().email("ana@nord.io").on_send(move |v: &String| said.set(format!("send {v}").into()))))
}

#[test]
fn magic_link_form_overrides_copy() {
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
