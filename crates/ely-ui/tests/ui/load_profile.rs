//! 2289 LoadProfile: generated from compose; renders and answers its checks.

use ely_nsh_industry::{load_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_profile().days(vec!["Mon".into()]).hours(vec!["08".into(), "09".into()]).values(vec![vec![620.0, 910.0]]).peak("Tue 14:00, 1 340 kW"))))
}

#[test]
fn load_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Tue 14:00/").unwrap(), "missing {}; on screen: {:?}", "text:/Tue 14:00/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LF_LEGEND".into(), "QV0S0 | QV0S1".into()), ("LF_PEAK".into(), "QV1S0".into()), ("LF_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_profile().days(vec!["Mon".into()]).hours(vec!["08".into(), "09".into()]).values(vec![vec![620.0, 910.0]]).peak("Tue 14:00, 1 340 kW"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_profile().days(vec!["Mon".into()]).hours(vec!["08".into(), "09".into()]).values(vec![vec![620.0, 910.0]]).peak("Tue 14:00, 1 340 kW"))))
}

#[test]
fn load_profile_overrides_copy() {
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
