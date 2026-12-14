//! 2461 CasualtyCount: generated from compose; renders and answers its checks.

use ely_nsh_gov::{casualty_count};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(casualty_count().counts(vec![0, 14, 3, 120]).areas(vec!["Riverside".into()]).by_area(vec![vec![0.0], vec![14.0], vec![3.0], vec![120.0]]).updated("10:30"))))
}

#[test]
fn casualty_count_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Riverside$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Riverside$/i", app.screen().texts());
    assert!(app.screen().matches("text:/10:30/i").unwrap(), "missing {}; on screen: {:?}", "text:/10:30/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CY_AREAS".into(), "QV0S0".into()), ("CY_KINDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("CY_TITLE".into(), "QV2S0".into()), ("CY_UPDATED".into(), "QV3S0 {time}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(casualty_count().counts(vec![0, 14, 3, 120]).areas(vec!["Riverside".into()]).by_area(vec![vec![0.0], vec![14.0], vec![3.0], vec![120.0]]).updated("10:30"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(casualty_count().counts(vec![0, 14, 3, 120]).areas(vec!["Riverside".into()]).by_area(vec![vec![0.0], vec![14.0], vec![3.0], vec![120.0]]).updated("10:30"))))
}

#[test]
fn casualty_count_overrides_copy() {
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
