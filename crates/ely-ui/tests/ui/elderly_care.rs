//! 2516 ElderlyCare: generated from compose; renders and answers its checks.

use ely_nsh_gov::{elderly_care};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(elderly_care().services(vec!["Meal delivery".into()]).hints(vec!["Lunch at home".into()]).costs(vec!["8 a day".into()]).on_call(move || said.set("call".into())))))
}

#[test]
fn elderly_care_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Lunch at home$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Lunch at home$/i", app.screen().texts());
    app.press("text:CALL HELPLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EL_CALL".into(), "QV0S0".into()), ("EL_DAY".into(), "QV1S0".into()), ("EL_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("EL_MONTH_KEYS".into(), "QV3S0 | QV3S1".into()), ("EL_REQUEST".into(), "QV4S0".into()), ("EL_SERVICES".into(), "QV5S0".into()), ("EL_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(elderly_care().services(vec!["Meal delivery".into()]).hints(vec!["Lunch at home".into()]).costs(vec!["8 a day".into()]).on_call(move || said.set("call".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(elderly_care().services(vec!["Meal delivery".into()]).hints(vec!["Lunch at home".into()]).costs(vec!["8 a day".into()]).on_call(move || said.set("call".into())))))
}

#[test]
fn elderly_care_overrides_copy() {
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
