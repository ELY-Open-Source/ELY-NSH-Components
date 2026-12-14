//! 1228 MigrationList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{migration_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(migration_list().versions(vec!["001".into(), "002".into()]).names(vec!["init".into(), "add_index".into()]).applied(vec!["1 Dec".into(), "".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn migration_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN PENDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MG_ACTIONS".into(), "QV0S0".into()), ("MG_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("MG_EMPTY".into(), "QV2S0".into()), ("MG_KEYS".into(), "QV3S0 | QV3S1".into()), ("MG_LABEL".into(), "QV4S0".into()), ("MG_PENDING".into(), "QV5S0 {n}".into()), ("MG_SORT".into(), "QV6S0 {column}".into()), ("MG_STATES".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(migration_list().versions(vec!["001".into(), "002".into()]).names(vec!["init".into(), "add_index".into()]).applied(vec!["1 Dec".into(), "".into()]).on_run(move || said.set("run".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(migration_list().versions(vec!["001".into(), "002".into()]).names(vec!["init".into(), "add_index".into()]).applied(vec!["1 Dec".into(), "".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn migration_list_overrides_copy() {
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
