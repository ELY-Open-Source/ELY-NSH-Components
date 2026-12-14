//! 1264 VariablesInspector: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{variables_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(variables_inspector().frame("main").sections(vec!["Locals".into()]).counts(vec![2]).names(vec!["count".into(), "name".into()]).values(vec!["3".into(), "\"ada\"".into()]))))
}

#[test]
fn variables_inspector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\"ada\"/").unwrap(), "missing {}; on screen: {:?}", "text:/\"ada\"/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VI_EMPTY".into(), "QV0S0".into()), ("VI_FRAME".into(), "QV1S0 {frame}".into()), ("VI_LABEL".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(variables_inspector().frame("main").sections(vec!["Locals".into()]).counts(vec![2]).names(vec!["count".into(), "name".into()]).values(vec!["3".into(), "\"ada\"".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(variables_inspector().frame("main").sections(vec!["Locals".into()]).counts(vec![2]).names(vec!["count".into(), "name".into()]).values(vec!["3".into(), "\"ada\"".into()]))))
}

#[test]
fn variables_inspector_overrides_copy() {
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
