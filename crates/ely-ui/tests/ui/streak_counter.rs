//! 1028 StreakCounter: generated from compose; renders and answers its checks.

use ely_nsh_education::{streak_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(streak_counter().days(12).best(30).week(vec![0, 1]).freezes(2).on_freeze(move || said.set("freeze".into()))))
}

#[test]
fn streak_counter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FREEZE (2)").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:freeze").unwrap(), "missing {}; on screen: {:?}", "text:said:freeze", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_BEST".into(), "QV0S0 {n}".into()), ("SC_DAYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("SC_FREEZE".into(), "QV2S0 {n}".into()), ("SC_MISSED".into(), "QV3S0".into()), ("SC_STREAK".into(), "QV4S0".into()), ("SC_STUDIED".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(streak_counter().days(12).best(30).week(vec![0, 1]).freezes(2).on_freeze(move || said.set("freeze".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(streak_counter().days(12).best(30).week(vec![0, 1]).freezes(2).on_freeze(move || said.set("freeze".into()))))
}

#[test]
fn streak_counter_overrides_copy() {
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
