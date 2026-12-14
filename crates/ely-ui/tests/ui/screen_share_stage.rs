//! 0959 ScreenShareStage: generated from compose; renders and answers its checks.

use ely_nsh_education::{screen_share_stage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(screen_share_stage().title("Slides").presenter("Ms Lund").on_request(move || said.set("request".into()))))
}

#[test]
fn screen_share_stage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST SHARE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request").unwrap(), "missing {}; on screen: {:?}", "text:said:request", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_LIVE".into(), "QV0S0".into()), ("SS_MORE".into(), "QV1S0 {n}".into()), ("SS_OVERFLOW".into(), "QV2S0 {n}".into()), ("SS_PAUSE".into(), "QV3S0".into()), ("SS_PAUSED".into(), "QV4S0".into()), ("SS_PLAY".into(), "QV5S0".into()), ("SS_PRESENTING".into(), "QV6S0 {name}".into()), ("SS_REQUEST".into(), "QV7S0".into()), ("SS_STOP".into(), "QV8S0".into()), ("SS_TIMECODE".into(), "QV9S0 {t}".into()), ("SS_VIEWERS".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(screen_share_stage().title("Slides").presenter("Ms Lund").on_request(move || said.set("request".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(screen_share_stage().title("Slides").presenter("Ms Lund").on_request(move || said.set("request".into()))))
}

#[test]
fn screen_share_stage_overrides_copy() {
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
