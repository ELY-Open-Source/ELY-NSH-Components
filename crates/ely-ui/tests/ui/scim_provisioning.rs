//! 1092 ScimProvisioning: generated from compose; renders and answers its checks.

use ely_nsh_saas::{scim_provisioning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scim_provisioning().endpoint("https://api.nord.io/scim/v2").token("tok").lines(vec!["INFO: synced 4 users".into()]).on_rotate(move || said.set("rotate".into())))))
}

#[test]
fn scim_provisioning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ROTATE TOKEN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ROTATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rotate").unwrap(), "missing {}; on screen: {:?}", "text:said:rotate", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_COPY".into(), "QV0S0".into()), ("SC_COPY_TOKEN".into(), "QV1S0".into()), ("SC_ENABLE".into(), "QV2S0".into()), ("SC_ENDPOINT".into(), "QV3S0".into()), ("SC_FILTER".into(), "QV4S0".into()), ("SC_FOLLOW".into(), "QV5S0".into()), ("SC_HINT".into(), "QV6S0".into()), ("SC_LEVELS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("SC_LOG".into(), "QV8S0".into()), ("SC_NO".into(), "QV9S0".into()), ("SC_OFF".into(), "QV10S0".into()), ("SC_ON".into(), "QV11S0".into()), ("SC_PAUSED".into(), "QV12S0".into()), ("SC_REVEAL".into(), "QV13S0".into()), ("SC_ROTATE".into(), "QV14S0".into()), ("SC_ROTATED".into(), "QV15S0".into()), ("SC_ROTATE_SURE".into(), "QV16S0".into()), ("SC_TOKEN".into(), "QV17S0".into()), ("SC_YES".into(), "QV18S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scim_provisioning().endpoint("https://api.nord.io/scim/v2").token("tok").lines(vec!["INFO: synced 4 users".into()]).on_rotate(move || said.set("rotate".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scim_provisioning().endpoint("https://api.nord.io/scim/v2").token("tok").lines(vec!["INFO: synced 4 users".into()]).on_rotate(move || said.set("rotate".into())))))
}

#[test]
fn scim_provisioning_overrides_copy() {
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
