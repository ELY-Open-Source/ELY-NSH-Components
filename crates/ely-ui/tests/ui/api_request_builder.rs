//! 1216 ApiRequestBuilder: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{api_request_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(api_request_builder().url("https://api.acme.dev/users").headers(vec!["Accept=application/json".into()]).on_send(move |e: &ely_nsh_devtools::ApiRequestBuilderEvent| { let ely_nsh_devtools::ApiRequestBuilderEvent::Send(m, u, h, _) = e; said.set(format!("send {m} {} {}", u.len(), h.len()).into()) }))))
}

#[test]
fn api_request_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0 26 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0 26 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AB_ADD".into(), "QV0S0".into()), ("AB_BODY".into(), "QV1S0".into()), ("AB_BODY_HINT".into(), "QV2S0".into()), ("AB_CHECKED".into(), "QV3S0 {item}".into()), ("AB_DUPLICATE".into(), "QV4S0".into()), ("AB_HEADERS".into(), "QV5S0".into()), ("AB_KEY".into(), "QV6S0".into()), ("AB_METHOD".into(), "QV7S0".into()), ("AB_METHODS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4".into()), ("AB_PARTS".into(), "QV9S0".into()), ("AB_REMOVE".into(), "QV10S0 {name}".into()), ("AB_SEND".into(), "QV11S0".into()), ("AB_TABS".into(), "QV12S0 | QV12S1".into()), ("AB_URL".into(), "QV13S0".into()), ("AB_URL_HINT".into(), "QV14S0".into()), ("AB_VALUE".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(api_request_builder().url("https://api.acme.dev/users").headers(vec!["Accept=application/json".into()]).on_send(move |e: &ely_nsh_devtools::ApiRequestBuilderEvent| { let ely_nsh_devtools::ApiRequestBuilderEvent::Send(m, u, h, _) = e; said.set(format!("send {m} {} {}", u.len(), h.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(api_request_builder().url("https://api.acme.dev/users").headers(vec!["Accept=application/json".into()]).on_send(move |e: &ely_nsh_devtools::ApiRequestBuilderEvent| { let ely_nsh_devtools::ApiRequestBuilderEvent::Send(m, u, h, _) = e; said.set(format!("send {m} {} {}", u.len(), h.len()).into()) }))))
}

#[test]
fn api_request_builder_overrides_copy() {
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
