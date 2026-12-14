//! 1267 TerminalSplit: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{terminal_split};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terminal_split().titles(vec!["server".into(), "tests".into()]).first(vec!["listening on 8080".into()]).second(vec!["12 passed".into()]).prompt("$"))))
}

#[test]
fn terminal_split_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/listening on 8080/").unwrap(), "missing {}; on screen: {:?}", "text:/listening on 8080/", app.screen().texts());
    assert!(app.screen().matches("text:/12 passed/").unwrap(), "missing {}; on screen: {:?}", "text:/12 passed/", app.screen().texts());
    app.press("text:STACKED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/12 passed/").unwrap(), "missing {}; on screen: {:?}", "text:/12 passed/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TX_CONSOLE".into(), "QV0S0".into()), ("TX_LAYOUT".into(), "QV1S0".into()), ("TX_LAYOUTS".into(), "QV2S0 | QV2S1".into()), ("TX_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terminal_split().titles(vec!["server".into(), "tests".into()]).first(vec!["listening on 8080".into()]).second(vec!["12 passed".into()]).prompt("$"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terminal_split().titles(vec!["server".into(), "tests".into()]).first(vec!["listening on 8080".into()]).second(vec!["12 passed".into()]).prompt("$"))))
}

#[test]
fn terminal_split_overrides_copy() {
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
