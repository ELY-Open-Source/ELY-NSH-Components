//! 1257 ProblemsPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{problems_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(problems_panel().files(vec!["main.rs".into()]).owners(vec![0, 0]).levels(vec![0, 1]).messages(vec!["mismatched types".into(), "unused variable".into()]).lines(vec![4, 9]))))
}

#[test]
fn problems_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mismatched types/").unwrap(), "missing {}; on screen: {:?}", "text:/mismatched types/", app.screen().texts());
    app.press("text:WARNINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/mismatched types/").unwrap(), "still shows {}; on screen: {:?}", "text:/mismatched types/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PB_COUNTS".into(), "QV0S0".into()), ("PB_COUNT_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PB_LABEL".into(), "QV2S0".into()), ("PB_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("PB_LINE".into(), "QV4S0 {line} {message}".into()), ("PB_SHOW".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(problems_panel().files(vec!["main.rs".into()]).owners(vec![0, 0]).levels(vec![0, 1]).messages(vec!["mismatched types".into(), "unused variable".into()]).lines(vec![4, 9]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(problems_panel().files(vec!["main.rs".into()]).owners(vec![0, 0]).levels(vec![0, 1]).messages(vec!["mismatched types".into(), "unused variable".into()]).lines(vec![4, 9]))))
}

#[test]
fn problems_panel_overrides_copy() {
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
