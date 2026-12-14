//! 1268 CommandHistory: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{command_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(command_history().commands(vec!["cargo test".into(), "git status".into()]).codes(vec![0, 0]).durations(vec!["12 s".into(), "0.1 s".into()]).times(vec!["09:12".into(), "09:10".into()]).on_run(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn command_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 0").unwrap(), "missing {}; on screen: {:?}", "text:said:run 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CH_CLEAR".into(), "QV0S0".into()), ("CH_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("CH_COPY".into(), "QV2S0".into()), ("CH_EMPTY".into(), "QV3S0".into()), ("CH_FIND".into(), "QV4S0".into()), ("CH_FIND_HINT".into(), "QV5S0".into()), ("CH_LABEL".into(), "QV6S0".into()), ("CH_RUN".into(), "QV7S0".into()), ("CH_SORT".into(), "QV8S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(command_history().commands(vec!["cargo test".into(), "git status".into()]).codes(vec![0, 0]).durations(vec!["12 s".into(), "0.1 s".into()]).times(vec!["09:12".into(), "09:10".into()]).on_run(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(command_history().commands(vec!["cargo test".into(), "git status".into()]).codes(vec![0, 0]).durations(vec!["12 s".into(), "0.1 s".into()]).times(vec!["09:12".into(), "09:10".into()]).on_run(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn command_history_overrides_copy() {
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
