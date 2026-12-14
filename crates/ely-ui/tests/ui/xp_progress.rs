//! 1029 XpProgress: generated from compose; renders and answers its checks.

use ely_nsh_education::{xp_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(xp_progress().level(7).xp(340.0).next(500.0).gains(vec!["+40".into()]).reasons(vec!["Quiz: Fractions".into()])))
}

#[test]
fn xp_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Quiz: Fractions").unwrap(), "missing {}; on screen: {:?}", "text:Quiz: Fractions", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("XP_LEVEL".into(), "QV0S0".into()), ("XP_LV".into(), "QV1S0".into()), ("XP_READOUT".into(), "QV2S0 {xp} {next}".into()), ("XP_RECENT".into(), "QV3S0".into()), ("XP_TO_NEXT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(xp_progress().level(7).xp(340.0).next(500.0).gains(vec!["+40".into()]).reasons(vec!["Quiz: Fractions".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(xp_progress().level(7).xp(340.0).next(500.0).gains(vec!["+40".into()]).reasons(vec!["Quiz: Fractions".into()])))
}

#[test]
fn xp_progress_overrides_copy() {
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
