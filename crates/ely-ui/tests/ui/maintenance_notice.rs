//! 1152 MaintenanceNotice: generated from compose; renders and answers its checks.

use ely_nsh_saas::{maintenance_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(maintenance_notice().title("Database upgrade").starts(1.0).window("Sun 02:00–03:00 UTC").parts(vec!["API".into()]).on_subscribe(move || said.set("sub".into()))))
}

#[test]
fn maintenance_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:IN PROGRESS").unwrap(), "missing {}; on screen: {:?}", "text:IN PROGRESS", app.screen().texts());
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sub").unwrap(), "missing {}; on screen: {:?}", "text:said:sub", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MN_LEFT".into(), "QV0S0".into()), ("MN_META".into(), "QV1S0".into()), ("MN_SUBSCRIBE".into(), "QV2S0".into()), ("MN_UNDERWAY".into(), "QV3S0".into()), ("MN_UNITS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(maintenance_notice().title("Database upgrade").starts(1.0).window("Sun 02:00–03:00 UTC").parts(vec!["API".into()]).on_subscribe(move || said.set("sub".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(maintenance_notice().title("Database upgrade").starts(1.0).window("Sun 02:00–03:00 UTC").parts(vec!["API".into()]).on_subscribe(move || said.set("sub".into()))))
}

#[test]
fn maintenance_notice_overrides_copy() {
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
