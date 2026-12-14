//! 1122 GeneralSettings: generated from compose; renders and answers its checks.

use ely_nsh_saas::{general_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(general_settings().name("Acme").slug("acme").domain("app.example.com").languages(vec!["English".into(), "Norsk".into()]).zone("Europe/Oslo").on_save(move |e: &ely_nsh_saas::GeneralSettingsEvent| { let ely_nsh_saas::GeneralSettingsEvent::Save(n, s, _, l) = e; said.set(format!("save {n} {s} {l}").into()) }))))
}

#[test]
fn general_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NORSK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE CHANGES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Acme acme 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save Acme acme 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GN_ADDRESS".into(), "QV0S0".into()), ("GN_ADDRESS_HINT".into(), "QV1S0".into()), ("GN_LANGUAGE".into(), "QV2S0".into()), ("GN_NAME".into(), "QV3S0".into()), ("GN_SAVE".into(), "QV4S0".into()), ("GN_TITLE".into(), "QV5S0".into()), ("GN_ZONE".into(), "QV6S0".into()), ("GN_ZONE_HINT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(general_settings().name("Acme").slug("acme").domain("app.example.com").languages(vec!["English".into(), "Norsk".into()]).zone("Europe/Oslo").on_save(move |e: &ely_nsh_saas::GeneralSettingsEvent| { let ely_nsh_saas::GeneralSettingsEvent::Save(n, s, _, l) = e; said.set(format!("save {n} {s} {l}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(general_settings().name("Acme").slug("acme").domain("app.example.com").languages(vec!["English".into(), "Norsk".into()]).zone("Europe/Oslo").on_save(move |e: &ely_nsh_saas::GeneralSettingsEvent| { let ely_nsh_saas::GeneralSettingsEvent::Save(n, s, _, l) = e; said.set(format!("save {n} {s} {l}").into()) }))))
}

#[test]
fn general_settings_overrides_copy() {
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
