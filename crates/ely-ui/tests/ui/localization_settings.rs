//! 1136 LocalizationSettings: generated from compose; renders and answers its checks.

use ely_nsh_saas::{localization_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(localization_settings().languages(vec!["English".into()]).dates(vec!["2026-12-10".into(), "10.12.2026".into()]).numbers(vec!["1,234.5".into()]).on_save(move |e: &ely_nsh_saas::LocalizationSettingsEvent| { let ely_nsh_saas::LocalizationSettingsEvent::Save(_, _, d, _, _) = e; said.set(format!("date {d}").into()) }))))
}

#[test]
fn localization_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:10.12.2026").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/10.12.2026 · 1,234.5$/").unwrap(), "missing {}; on screen: {:?}", "text:/10.12.2026 · 1,234.5$/", app.screen().texts());
    app.press("text:SAVE SETTINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:date 1").unwrap(), "missing {}; on screen: {:?}", "text:said:date 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LO_CLEAR".into(), "QV0S0".into()), ("LO_DATE".into(), "QV1S0".into()), ("LO_DAYS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("LO_DEFAULT".into(), "QV3S0".into()), ("LO_NUMBER".into(), "QV4S0".into()), ("LO_OFFERED".into(), "QV5S0".into()), ("LO_PICK".into(), "QV6S0".into()), ("LO_REMOVE".into(), "QV7S0 {item}".into()), ("LO_SAMPLE".into(), "QV8S0 {date} {number}".into()), ("LO_SAVE".into(), "QV9S0".into()), ("LO_TITLE".into(), "QV10S0".into()), ("LO_WEEK".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(localization_settings().languages(vec!["English".into()]).dates(vec!["2026-12-10".into(), "10.12.2026".into()]).numbers(vec!["1,234.5".into()]).on_save(move |e: &ely_nsh_saas::LocalizationSettingsEvent| { let ely_nsh_saas::LocalizationSettingsEvent::Save(_, _, d, _, _) = e; said.set(format!("date {d}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(localization_settings().languages(vec!["English".into()]).dates(vec!["2026-12-10".into(), "10.12.2026".into()]).numbers(vec!["1,234.5".into()]).on_save(move |e: &ely_nsh_saas::LocalizationSettingsEvent| { let ely_nsh_saas::LocalizationSettingsEvent::Save(_, _, d, _, _) = e; said.set(format!("date {d}").into()) }))))
}

#[test]
fn localization_settings_overrides_copy() {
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
