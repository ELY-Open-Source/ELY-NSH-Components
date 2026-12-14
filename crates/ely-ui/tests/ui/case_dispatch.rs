//! 2437 CaseDispatch: generated from compose; renders and answers its checks.

use ely_nsh_gov::{case_dispatch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_dispatch().cases(vec!["Blocked drain".into(), "Fallen tree".into()]).places(vec!["Elm Rd".into(), "Park Ave".into()]).details(vec![vec!["Drainage".into()], vec!["Greenery".into()]]).teams(vec!["Crew 3".into()]))))
}

#[test]
fn case_dispatch_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Fallen tree$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Greenery$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Greenery$/i", app.screen().texts());
    assert!(app.screen().matches("text:DISPATCH TEAM").unwrap(), "missing {}; on screen: {:?}", "text:DISPATCH TEAM", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CD_NONE".into(), "QV0S0".into()), ("CD_PICK".into(), "QV1S0".into()), ("CD_SEND".into(), "QV2S0".into()), ("CD_TEAM".into(), "QV3S0".into()), ("CD_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CD_WAITING".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_dispatch().cases(vec!["Blocked drain".into(), "Fallen tree".into()]).places(vec!["Elm Rd".into(), "Park Ave".into()]).details(vec![vec!["Drainage".into()], vec!["Greenery".into()]]).teams(vec!["Crew 3".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_dispatch().cases(vec!["Blocked drain".into(), "Fallen tree".into()]).places(vec!["Elm Rd".into(), "Park Ave".into()]).details(vec![vec!["Drainage".into()], vec!["Greenery".into()]]).teams(vec!["Crew 3".into()]))))
}

#[test]
fn case_dispatch_overrides_copy() {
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
