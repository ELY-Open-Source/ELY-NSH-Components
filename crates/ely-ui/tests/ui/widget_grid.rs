//! 1074 WidgetGrid: generated from compose; renders and answers its checks.

use ely_nsh_saas::{widget_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(widget_grid().titles(vec!["MRR".into(), "Churn".into()]).readings(vec!["48k".into(), "2%".into()]).values(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).on_edit(move |v: &bool| said.set(format!("edit {v}").into()))))
}

#[test]
fn widget_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT LAYOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit true").unwrap(), "missing {}; on screen: {:?}", "text:said:edit true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WG_EDIT".into(), "QV0S0".into()), ("WG_REMOVE".into(), "QV1S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(widget_grid().titles(vec!["MRR".into(), "Churn".into()]).readings(vec!["48k".into(), "2%".into()]).values(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).on_edit(move |v: &bool| said.set(format!("edit {v}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(widget_grid().titles(vec!["MRR".into(), "Churn".into()]).readings(vec!["48k".into(), "2%".into()]).values(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).on_edit(move |v: &bool| said.set(format!("edit {v}").into()))))
}

#[test]
fn widget_grid_overrides_copy() {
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
