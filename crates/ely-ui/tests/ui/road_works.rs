//! 2483 RoadWorks: generated from compose; renders and answers its checks.

use ely_nsh_gov::{road_works};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(road_works().works(vec!["Resurface Elm Rd".into()]).dates(vec!["Dec 1-14".into()]).detours(vec!["Via Oak St".into()]).closures(1).on_detours(move || said.set("detours".into())))))
}

#[test]
fn road_works_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Resurface Elm Rd$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Resurface Elm Rd$/i", app.screen().texts());
    app.press("text:VIEW DETOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:detours").unwrap(), "missing {}; on screen: {:?}", "text:said:detours", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RW_BODY".into(), "QV0S0".into()), ("RW_CLOSED".into(), "QV1S0 {n}".into()), ("RW_DETOURS".into(), "QV2S0".into()), ("RW_JOBS".into(), "QV3S0".into()), ("RW_NOW".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(road_works().works(vec!["Resurface Elm Rd".into()]).dates(vec!["Dec 1-14".into()]).detours(vec!["Via Oak St".into()]).closures(1).on_detours(move || said.set("detours".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(road_works().works(vec!["Resurface Elm Rd".into()]).dates(vec!["Dec 1-14".into()]).detours(vec!["Via Oak St".into()]).closures(1).on_detours(move || said.set("detours".into())))))
}

#[test]
fn road_works_overrides_copy() {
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
