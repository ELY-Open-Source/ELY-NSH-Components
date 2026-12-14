//! 1137 DataRetention: generated from compose; renders and answers its checks.

use ely_nsh_saas::{data_retention};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_retention().kinds(vec!["Logs".into(), "Files".into()]).days(vec![30.0, 365.0]).max(730.0).on_save(move |v: &Vec<f64>| said.set(format!("save {v:?}").into())))))
}

#[test]
fn data_retention_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE POLICY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save [30.0, 365.0]").unwrap(), "missing {}; on screen: {:?}", "text:said:save [30.0, 365.0]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DT_DAYS".into(), "QV0S0 {n}".into()), ("DT_FORMAT".into(), "QV1S0 {value}".into()), ("DT_KEEP".into(), "QV2S0".into()), ("DT_KIND".into(), "QV3S0".into()), ("DT_POLICY".into(), "QV4S0".into()), ("DT_SAVE".into(), "QV5S0".into()), ("DT_WARN".into(), "QV6S0".into()), ("DT_WARN_BODY".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_retention().kinds(vec!["Logs".into(), "Files".into()]).days(vec![30.0, 365.0]).max(730.0).on_save(move |v: &Vec<f64>| said.set(format!("save {v:?}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_retention().kinds(vec!["Logs".into(), "Files".into()]).days(vec![30.0, 365.0]).max(730.0).on_save(move |v: &Vec<f64>| said.set(format!("save {v:?}").into())))))
}

#[test]
fn data_retention_overrides_copy() {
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
