//! 0854 FollowUpScheduler: generated from compose; renders and answers its checks.

use ely_nsh_medical::{follow_up_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(follow_up_scheduler().start("2026-12-14").on_interval(move |i: &u32| said.set(format!("soon {i}").into()))))
}

#[test]
fn follow_up_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1 MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:soon 2").unwrap(), "missing {}; on screen: {:?}", "text:said:soon 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FU_BOOK".into(), "QV0S0".into()), ("FU_INTERVALS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("FU_NOW".into(), "QV2S0".into()), ("FU_SOON".into(), "QV3S0".into()), ("FU_WEEK".into(), "QV4S0".into()), ("FU_WEEKDAYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(follow_up_scheduler().start("2026-12-14").on_interval(move |i: &u32| said.set(format!("soon {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(follow_up_scheduler().start("2026-12-14").on_interval(move |i: &u32| said.set(format!("soon {i}").into()))))
}

#[test]
fn follow_up_scheduler_overrides_copy() {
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
