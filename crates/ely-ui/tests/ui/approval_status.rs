//! 1469 ApprovalStatus: generated from compose; renders and answers its checks.

use ely_nsh_video::{approval_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(approval_status().stage(1).on_decide(move |k: &u32| said.set(format!("decide {k}").into())))))
}

#[test]
fn approval_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 1").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AS_COMPLETE".into(), "QV0S0".into()), ("AS_CURRENT".into(), "QV1S0".into()), ("AS_DECIDE".into(), "QV2S0".into()), ("AS_KEYS".into(), "QV3S0 | QV3S1".into()), ("AS_STAGES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("AS_STEP".into(), "QV5S0 {n} {total} {name} {state}".into()), ("AS_UPCOMING".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(approval_status().stage(1).on_decide(move |k: &u32| said.set(format!("decide {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(approval_status().stage(1).on_decide(move |k: &u32| said.set(format!("decide {k}").into())))))
}

#[test]
fn approval_status_overrides_copy() {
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
