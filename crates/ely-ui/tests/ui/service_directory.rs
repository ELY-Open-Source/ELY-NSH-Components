//! 2413 ServiceDirectory: generated from compose; renders and answers its checks.

use ely_nsh_gov::{service_directory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_directory().topics(vec!["Housing".into(), "Business".into()]).services(vec!["Renew a lease".into(), "Register a firm".into()]).notes(vec!["Online".into(), "In person".into()]).groups(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn service_directory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Renew a lease$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Renew a lease$/i", app.screen().texts());
    assert!(!app.screen().matches("text:/^Register a firm$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Register a firm$/i", app.screen().texts());
    app.press("text:/^Renew a lease$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_EMPTY".into(), "QV0S0".into()), ("SD_SERVICES".into(), "QV1S0".into()), ("SD_TOPICS".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_directory().topics(vec!["Housing".into(), "Business".into()]).services(vec!["Renew a lease".into(), "Register a firm".into()]).notes(vec!["Online".into(), "In person".into()]).groups(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_directory().topics(vec!["Housing".into(), "Business".into()]).services(vec!["Renew a lease".into(), "Register a firm".into()]).notes(vec!["Online".into(), "In person".into()]).groups(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn service_directory_overrides_copy() {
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
