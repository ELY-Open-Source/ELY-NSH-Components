//! 0585 BranchLocator: generated from compose; renders and answers its checks.

use ely_nsh_banking::{branch_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(branch_locator().names(vec!["HARBOR".into(), "MILL".into()]).details(vec![vec!["1 HARBOR ST".into()], vec!["9 MILL RD".into()]])
    .on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn branch_locator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MILL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:9 MILL RD").unwrap(), "missing {}; on screen: {:?}", "text:9 MILL RD", app.screen().texts());
    app.press("text:DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 1").unwrap(), "missing {}; on screen: {:?}", "text:said:go 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BR_BRANCH".into(), "QV0S0".into()), ("BR_CLEAR".into(), "QV1S0".into()), ("BR_DETAIL_NAMES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("BR_DIRECTIONS".into(), "QV3S0".into()), ("BR_EMPTY".into(), "QV4S0".into()), ("BR_LABEL".into(), "QV5S0".into()), ("BR_PLACEHOLDER".into(), "QV6S0".into()), ("BR_SEARCH".into(), "QV7S0".into()), ("BR_SERVICES".into(), "QV8S0".into()), ("BR_SERVICE_NAMES".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(branch_locator().names(vec!["HARBOR".into(), "MILL".into()]).details(vec![vec!["1 HARBOR ST".into()], vec!["9 MILL RD".into()]])
    .on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(branch_locator().names(vec!["HARBOR".into(), "MILL".into()]).details(vec![vec!["1 HARBOR ST".into()], vec!["9 MILL RD".into()]])
    .on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn branch_locator_overrides_copy() {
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
