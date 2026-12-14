//! 0784 PhotoProofCapture: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{photo_proof_capture};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_proof_capture().src("asset:/gallery/assets/take2.png").on_capture(move || said.set("capture".into()))))
}

#[test]
fn photo_proof_capture_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:capture").unwrap(), "missing {}; on screen: {:?}", "text:said:capture", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_CAMERA".into(), "QV0S0".into()), ("PP_CONTROLS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("PP_SEND".into(), "QV2S0 {n}".into()), ("PP_SHOTS".into(), "QV3S0".into()), ("PP_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_proof_capture().src("asset:/gallery/assets/take2.png").on_capture(move || said.set("capture".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_proof_capture().src("asset:/gallery/assets/take2.png").on_capture(move || said.set("capture".into()))))
}

#[test]
fn photo_proof_capture_overrides_copy() {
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
