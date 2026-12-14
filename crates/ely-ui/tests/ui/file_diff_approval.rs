//! 2558 FileDiffApproval: generated from compose; renders and answers its checks.

use ely_nsh_ai::{file_diff_approval};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_diff_approval().file("fares.py").before(vec!["rate = 1.0".into()]).after(vec!["rate = 1.04".into()]).on_approve(move || said.set("approve".into())))))
}

#[test]
fn file_diff_approval_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/fares\\.py/i").unwrap(), "missing {}; on screen: {:?}", "text:/fares\\.py/i", app.screen().texts());
    app.press("text:APPLY DIFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approve").unwrap(), "missing {}; on screen: {:?}", "text:said:approve", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FD_APPROVE".into(), "QV0S0".into()), ("FD_COUNTS".into(), "QV1S0 {n} | QV1S1 {n}".into()), ("FD_MODES".into(), "QV2S0 | QV2S1".into()), ("FD_PENDING".into(), "QV3S0".into()), ("FD_REJECT".into(), "QV4S0".into()), ("FD_SIDES".into(), "QV5S0 | QV5S1".into()), ("FD_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_diff_approval().file("fares.py").before(vec!["rate = 1.0".into()]).after(vec!["rate = 1.04".into()]).on_approve(move || said.set("approve".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_diff_approval().file("fares.py").before(vec!["rate = 1.0".into()]).after(vec!["rate = 1.04".into()]).on_approve(move || said.set("approve".into())))))
}

#[test]
fn file_diff_approval_overrides_copy() {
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
