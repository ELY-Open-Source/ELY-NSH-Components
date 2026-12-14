//! 1145 SupportInbox: generated from compose; renders and answers its checks.

use ely_nsh_saas::{support_inbox};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(support_inbox().subjects(vec!["Cannot log in".into(), "Refund".into()]).requesters(vec!["Ana".into(), "Ben".into()]).statuses(vec![0, 1]).priorities(vec![3, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn support_inbox_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PENDING").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REFUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SX_LABEL".into(), "QV0S0".into()), ("SX_PRIORITIES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SX_QUEUES".into(), "QV2S0".into()), ("SX_QUEUE_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("SX_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 {n} | QV4S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(support_inbox().subjects(vec!["Cannot log in".into(), "Refund".into()]).requesters(vec!["Ana".into(), "Ben".into()]).statuses(vec![0, 1]).priorities(vec![3, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(support_inbox().subjects(vec!["Cannot log in".into(), "Refund".into()]).requesters(vec!["Ana".into(), "Ben".into()]).statuses(vec![0, 1]).priorities(vec![3, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn support_inbox_overrides_copy() {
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
