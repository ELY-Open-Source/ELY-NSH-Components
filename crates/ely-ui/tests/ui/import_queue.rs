//! 1429 ImportQueue: generated from compose; renders and answers its checks.

use ely_nsh_video::{import_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(import_queue().files(vec!["A002.mov".into()]).sizes(vec![4000000.0]).dates(vec!["Nov 2".into()]).on_start(move || said.set("start".into())))))
}

#[test]
fn import_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IMPORT ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IQ_DROP".into(), "QV0S0".into()), ("IQ_DROP_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 {n} | QV1S5".into()), ("IQ_LIST".into(), "QV2S0".into()), ("IQ_START".into(), "QV3S0".into()), ("IQ_TYPES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into()), ("IQ_WORDS".into(), "QV5S0 {name} | QV5S1 {name} | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5 | QV5S6 | QV5S7 | QV5S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(import_queue().files(vec!["A002.mov".into()]).sizes(vec![4000000.0]).dates(vec!["Nov 2".into()]).on_start(move || said.set("start".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(import_queue().files(vec!["A002.mov".into()]).sizes(vec![4000000.0]).dates(vec!["Nov 2".into()]).on_start(move || said.set("start".into())))))
}

#[test]
fn import_queue_overrides_copy() {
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
