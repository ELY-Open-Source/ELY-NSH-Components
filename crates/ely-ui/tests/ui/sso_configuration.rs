//! 1093 SsoConfiguration: generated from compose; renders and answers its checks.

use ely_nsh_saas::{sso_configuration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(sso_configuration().providers(vec!["Okta".into()]).callback("https://nord.io/sso/acs").on_test(move || said.set("test".into())))))
}

#[test]
fn sso_configuration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEST SSO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SO_CALLBACK".into(), "QV0S0".into()), ("SO_CALLBACK_HINT".into(), "QV1S0".into()), ("SO_CERT".into(), "QV2S0".into()), ("SO_CERT_HINT".into(), "QV3S0".into()), ("SO_ENFORCE".into(), "QV4S0".into()), ("SO_ENFORCE_HINT".into(), "QV5S0".into()), ("SO_ISSUER".into(), "QV6S0".into()), ("SO_OFF".into(), "QV7S0".into()), ("SO_ON".into(), "QV8S0".into()), ("SO_PICK".into(), "QV9S0".into()), ("SO_PROVIDER".into(), "QV10S0".into()), ("SO_SAVE".into(), "QV11S0".into()), ("SO_TEST".into(), "QV12S0".into()), ("SO_TITLE".into(), "QV13S0".into()), ("SO_URL".into(), "QV14S0".into()), ("SO_URL_HINT".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(sso_configuration().providers(vec!["Okta".into()]).callback("https://nord.io/sso/acs").on_test(move || said.set("test".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(sso_configuration().providers(vec!["Okta".into()]).callback("https://nord.io/sso/acs").on_test(move || said.set("test".into())))))
}

#[test]
fn sso_configuration_overrides_copy() {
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
