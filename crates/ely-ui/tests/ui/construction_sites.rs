//! 2449 ConstructionSites: generated from compose; renders and answers its checks.

use ely_nsh_gov::{construction_sites};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(construction_sites().sites(vec!["Metro Line 9".into()]).starts(vec![1]).durations(vec![90]).today(30).notices(vec!["Dust over limit".into()]).places(vec!["Metro Line 9".into()]).on_notice(move |i: &u32| said.set(format!("notice {i}").into())))))
}

#[test]
fn construction_sites_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Dust over limit$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notice 0").unwrap(), "missing {}; on screen: {:?}", "text:said:notice 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("CS_CLEAR".into(), "QV1S0".into()), ("CS_MARKS".into(), "QV2S0 | QV2S1 {n}".into()), ("CS_NOTICES".into(), "QV3S0".into()), ("CS_PLAN".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(construction_sites().sites(vec!["Metro Line 9".into()]).starts(vec![1]).durations(vec![90]).today(30).notices(vec!["Dust over limit".into()]).places(vec!["Metro Line 9".into()]).on_notice(move |i: &u32| said.set(format!("notice {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(construction_sites().sites(vec!["Metro Line 9".into()]).starts(vec![1]).durations(vec![90]).today(30).notices(vec!["Dust over limit".into()]).places(vec!["Metro Line 9".into()]).on_notice(move |i: &u32| said.set(format!("notice {i}").into())))))
}

#[test]
fn construction_sites_overrides_copy() {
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
