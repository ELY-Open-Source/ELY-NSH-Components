//! 1256 CodeMinimap: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{code_minimap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(code_minimap().lines((1..=40).map(|i| SharedString::from(format!("line {i}"))).collect::<Vec<_>>()).window(10))))
}

#[test]
fn code_minimap_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/line 10/").unwrap(), "missing {}; on screen: {:?}", "text:/line 10/", app.screen().texts());
    assert!(!app.screen().matches("text:/line 11/").unwrap(), "still shows {}; on screen: {:?}", "text:/line 11/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MM_COPY".into(), "QV0S0".into()), ("MM_FORMAT".into(), "QV1S0 {value}".into()), ("MM_LABEL".into(), "QV2S0".into()), ("MM_RANGE".into(), "QV3S0 {from} {to}".into()), ("MM_VIEW".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(code_minimap().lines((1..=40).map(|i| SharedString::from(format!("line {i}"))).collect::<Vec<_>>()).window(10))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(code_minimap().lines((1..=40).map(|i| SharedString::from(format!("line {i}"))).collect::<Vec<_>>()).window(10))))
}

#[test]
fn code_minimap_overrides_copy() {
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
