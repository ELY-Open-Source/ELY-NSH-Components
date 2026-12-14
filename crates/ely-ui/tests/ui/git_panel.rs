//! 1261 GitPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{git_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(git_panel().branch("main").files(vec!["a.rs".into(), "b.rs".into()]).statuses(vec!["M".into(), "A".into()]).staged(vec!["a.rs".into()]).on_commit(move |e: &ely_nsh_devtools::GitPanelEvent| { let ely_nsh_devtools::GitPanelEvent::Commit(k, _, f) = e; said.set(format!("commit {k} {}", f.join(",")).into()) }))))
}

#[test]
fn git_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/A b.rs$/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:COMMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:commit 0 a.rs,b.rs").unwrap(), "missing {}; on screen: {:?}", "text:said:commit 0 a.rs,b.rs", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GT_CHANGES".into(), "QV0S0 {n}".into()), ("GT_COMMIT".into(), "QV1S0".into()), ("GT_MESSAGE".into(), "QV2S0".into()), ("GT_MESSAGE_HINT".into(), "QV3S0".into()), ("GT_MORE".into(), "QV4S0".into()), ("GT_MORE_ITEMS".into(), "QV5S0 | QV5S1".into()), ("GT_STAGE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(git_panel().branch("main").files(vec!["a.rs".into(), "b.rs".into()]).statuses(vec!["M".into(), "A".into()]).staged(vec!["a.rs".into()]).on_commit(move |e: &ely_nsh_devtools::GitPanelEvent| { let ely_nsh_devtools::GitPanelEvent::Commit(k, _, f) = e; said.set(format!("commit {k} {}", f.join(",")).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(git_panel().branch("main").files(vec!["a.rs".into(), "b.rs".into()]).statuses(vec!["M".into(), "A".into()]).staged(vec!["a.rs".into()]).on_commit(move |e: &ely_nsh_devtools::GitPanelEvent| { let ely_nsh_devtools::GitPanelEvent::Commit(k, _, f) = e; said.set(format!("commit {k} {}", f.join(",")).into()) }))))
}

#[test]
fn git_panel_overrides_copy() {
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
