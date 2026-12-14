//! 1204 ErrorGroupList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{error_group_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(error_group_list().titles(vec!["TypeError".into(), "Timeout".into()]).messages(vec!["x is undefined".into(), "db".into()]).counts(vec![40, 3]).users(vec![12, 1]).trends(vec![vec![1.0, 4.0], vec![0.0, 1.0]]).on_resolve(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[test]
fn error_group_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESOLVE >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fix 1").unwrap(), "missing {}; on screen: {:?}", "text:said:fix 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EG_CLEAR".into(), "QV0S0".into()), ("EG_FIND".into(), "QV1S0".into()), ("EG_FIND_HINT".into(), "QV2S0".into()), ("EG_META".into(), "QV3S0 {n} {users}".into()), ("EG_OPEN".into(), "QV4S0".into()), ("EG_RESOLVE".into(), "QV5S0".into()), ("EG_TREND".into(), "QV6S0".into()), ("EG_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(error_group_list().titles(vec!["TypeError".into(), "Timeout".into()]).messages(vec!["x is undefined".into(), "db".into()]).counts(vec![40, 3]).users(vec![12, 1]).trends(vec![vec![1.0, 4.0], vec![0.0, 1.0]]).on_resolve(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(error_group_list().titles(vec!["TypeError".into(), "Timeout".into()]).messages(vec!["x is undefined".into(), "db".into()]).counts(vec![40, 3]).users(vec![12, 1]).trends(vec![vec![1.0, 4.0], vec![0.0, 1.0]]).on_resolve(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[test]
fn error_group_list_overrides_copy() {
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
