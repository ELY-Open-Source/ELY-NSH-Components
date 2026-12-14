//! 2196 LineOverview: generated from compose; renders and answers its checks.

use ely_nsh_industry::{line_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_overview().name("Line 3").shift("B").figures(vec!["1,204".into(), "81%".into(), "38/min".into()]).stations(vec!["Press".into(), "Weld".into()]).states(vec!["Running".into(), "Blocked".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn line_overview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/81%/i").unwrap(), "missing {}; on screen: {:?}", "text:/81%/i", app.screen().texts());
    app.press("text:/^Weld$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LO_EMPTY".into(), "QV0S0".into()), ("LO_FIGURES".into(), "QV1S0".into()), ("LO_STATIONS".into(), "QV2S0".into()), ("LO_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_overview().name("Line 3").shift("B").figures(vec!["1,204".into(), "81%".into(), "38/min".into()]).stations(vec!["Press".into(), "Weld".into()]).states(vec!["Running".into(), "Blocked".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_overview().name("Line 3").shift("B").figures(vec!["1,204".into(), "81%".into(), "38/min".into()]).stations(vec!["Press".into(), "Weld".into()]).states(vec!["Running".into(), "Blocked".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn line_overview_overrides_copy() {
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
