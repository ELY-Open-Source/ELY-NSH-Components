//! 1908 ReportQueue: generated from compose; renders and answers its checks.

use ely_nsh_social::{report_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_queue().items(vec!["Post 12".into()]).reasons(vec!["Spam".into()]).reporters(vec!["Ola".into()]).times(vec!["1 h".into()]))))
}

#[test]
fn report_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Post 12").unwrap(), "missing {}; on screen: {:?}", "text:Post 12", app.screen().texts());
    assert!(app.screen().matches("text:Select a report to review.").unwrap(), "missing {}; on screen: {:?}", "text:Select a report to review.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RX_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("RX_EMPTY".into(), "QV1S0".into()), ("RX_KEEP".into(), "QV2S0".into()), ("RX_LABEL".into(), "QV3S0".into()), ("RX_PICK".into(), "QV4S0".into()), ("RX_PICKED".into(), "QV5S0 {item}".into()), ("RX_REMOVE".into(), "QV6S0".into()), ("RX_SORT".into(), "QV7S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_queue().items(vec!["Post 12".into()]).reasons(vec!["Spam".into()]).reporters(vec!["Ola".into()]).times(vec!["1 h".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_queue().items(vec!["Post 12".into()]).reasons(vec!["Spam".into()]).reporters(vec!["Ola".into()]).times(vec!["1 h".into()]))))
}

#[test]
fn report_queue_overrides_copy() {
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
