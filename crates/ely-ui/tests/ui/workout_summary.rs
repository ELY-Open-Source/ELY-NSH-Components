//! 0921 WorkoutSummary: generated from compose; renders and answers its checks.

use ely_nsh_medical::{workout_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(workout_summary().kind("RUN").stats(vec!["32:10".into(), "5.2 KM".into()]).on_share(move || said.set("share".into()))))
}

#[test]
fn workout_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:5.2 KM").unwrap(), "missing {}; on screen: {:?}", "text:5.2 KM", app.screen().texts());
    app.press("text:SHARE WORKOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WK_BPM".into(), "QV0S0".into()), ("WK_FIELDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("WK_HR".into(), "QV2S0".into()), ("WK_MIN_KM".into(), "QV3S0".into()), ("WK_PACE".into(), "QV4S0".into()), ("WK_SHARE".into(), "QV5S0".into()), ("WK_STATS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(workout_summary().kind("RUN").stats(vec!["32:10".into(), "5.2 KM".into()]).on_share(move || said.set("share".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(workout_summary().kind("RUN").stats(vec!["32:10".into(), "5.2 KM".into()]).on_share(move || said.set("share".into()))))
}

#[test]
fn workout_summary_overrides_copy() {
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
