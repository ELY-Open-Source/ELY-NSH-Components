//! 0658 PhotoReviewUpload: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{photo_review_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_review_upload().files(vec!["DESK.JPG".into()]).progress(vec![0.4]).states(vec![1])))
}

#[test]
fn photo_review_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DESK.JPG").unwrap(), "missing {}; on screen: {:?}", "text:DESK.JPG", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PU_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("PU_DROP".into(), "QV1S0".into()), ("PU_DROP_LABELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5".into()), ("PU_LABELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 {name} | QV3S6 {rate} | QV3S7 {eta} | QV3S8 {n} {total} | QV3S9 | QV3S10 | QV3S11 | QV3S12".into()), ("PU_QUEUE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_review_upload().files(vec!["DESK.JPG".into()]).progress(vec![0.4]).states(vec![1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_review_upload().files(vec!["DESK.JPG".into()]).progress(vec![0.4]).states(vec![1])))
}

#[test]
fn photo_review_upload_overrides_copy() {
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
