//! 2463 VolunteerRoster: generated from compose; renders and answers its checks.

use ely_nsh_gov::{volunteer_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(volunteer_roster().names(vec!["Ada Wu".into(), "Ben Li".into()]).skills(vec!["First aid".into(), "Driver".into()]).hours(vec!["12".into(), "30".into()]).presence(vec![0, 2]))))
}

#[test]
fn volunteer_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Ben Li$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^30$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^30$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VR_CARD".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("VR_CLEAR".into(), "QV1S0".into()), ("VR_FIND".into(), "QV2S0".into()), ("VR_FIND_HINT".into(), "QV3S0".into()), ("VR_LIST".into(), "QV4S0".into()), ("VR_NONE".into(), "QV5S0".into()), ("VR_STATS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(volunteer_roster().names(vec!["Ada Wu".into(), "Ben Li".into()]).skills(vec!["First aid".into(), "Driver".into()]).hours(vec!["12".into(), "30".into()]).presence(vec![0, 2]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(volunteer_roster().names(vec!["Ada Wu".into(), "Ben Li".into()]).skills(vec!["First aid".into(), "Driver".into()]).hours(vec!["12".into(), "30".into()]).presence(vec![0, 2]))))
}

#[test]
fn volunteer_roster_overrides_copy() {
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
