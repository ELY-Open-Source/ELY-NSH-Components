//! 2220 RepairHistory: generated from compose; renders and answers its checks.

use ely_nsh_industry::{repair_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(repair_history().repairs(vec!["Seal replaced".into(), "Impeller swap".into()]).dates(vec!["Mar 2".into(), "Jan 9".into()]).notes(vec!["".into(), "".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn repair_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Impeller swap$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RH_LATEST".into(), "QV0S0".into()), ("RH_TITLE".into(), "QV1S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(repair_history().repairs(vec!["Seal replaced".into(), "Impeller swap".into()]).dates(vec!["Mar 2".into(), "Jan 9".into()]).notes(vec!["".into(), "".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(repair_history().repairs(vec!["Seal replaced".into(), "Impeller swap".into()]).dates(vec!["Mar 2".into(), "Jan 9".into()]).notes(vec!["".into(), "".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn repair_history_overrides_copy() {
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
