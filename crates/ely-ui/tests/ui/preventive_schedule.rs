//! 2209 PreventiveSchedule: generated from compose; renders and answers its checks.

use ely_nsh_industry::{preventive_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preventive_schedule().tasks(vec!["Lube P-101".into(), "Belt check".into()]).starts(vec![2, 9]).days(vec![1, 2]).today(1))))
}

#[test]
fn preventive_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Lube P-101/i").unwrap(), "missing {}; on screen: {:?}", "text:/Lube P-101/i", app.screen().texts());
    assert!(app.screen().matches("text:/Preventive schedule/i >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:/Preventive schedule/i >> nth=0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("PS_DUE".into(), "QV1S0 {n}".into()), ("PS_MARKS".into(), "QV2S0 | QV2S1 {n}".into()), ("PS_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preventive_schedule().tasks(vec!["Lube P-101".into(), "Belt check".into()]).starts(vec![2, 9]).days(vec![1, 2]).today(1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preventive_schedule().tasks(vec!["Lube P-101".into(), "Belt check".into()]).starts(vec![2, 9]).days(vec![1, 2]).today(1))))
}

#[test]
fn preventive_schedule_overrides_copy() {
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
