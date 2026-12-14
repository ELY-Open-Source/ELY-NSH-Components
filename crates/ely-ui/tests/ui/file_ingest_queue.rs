//! 2583 FileIngestQueue: generated from compose; renders and answers its checks.

use ely_nsh_ai::{file_ingest_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_ingest_queue().files(vec!["handbook.pdf".into()]).progress(vec![0.5]).states(vec![1]).rates(vec![2048.0]).etas(vec![12.0]))))
}

#[test]
fn file_ingest_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/handbook\\.pdf/i").unwrap(), "missing {}; on screen: {:?}", "text:/handbook\\.pdf/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FI_DROP".into(), "QV0S0".into()), ("FI_DROP_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 {n} | QV1S5".into()), ("FI_TITLE".into(), "QV2S0".into()), ("FI_TYPES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("FI_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 {name} | QV4S6 {rate} | QV4S7 {eta} | QV4S8 {n} {total} | QV4S9 | QV4S10 | QV4S11 | QV4S12".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_ingest_queue().files(vec!["handbook.pdf".into()]).progress(vec![0.5]).states(vec![1]).rates(vec![2048.0]).etas(vec![12.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_ingest_queue().files(vec!["handbook.pdf".into()]).progress(vec![0.5]).states(vec![1]).rates(vec![2048.0]).etas(vec![12.0]))))
}

#[test]
fn file_ingest_queue_overrides_copy() {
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
