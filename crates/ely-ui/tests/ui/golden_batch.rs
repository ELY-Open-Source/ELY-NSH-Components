//! 2294 GoldenBatch: generated from compose; renders and answers its checks.

use ely_nsh_industry::{golden_batch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(golden_batch().batch("B-24117").golden(vec![1.0, 1.0]).current(vec![0.9, 1.1]).progress(55.0).score(93))))
}

#[test]
fn golden_batch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:B-24117").unwrap(), "missing {}; on screen: {:?}", "text:B-24117", app.screen().texts());
    assert!(app.screen().matches("text:/93/").unwrap(), "missing {}; on screen: {:?}", "text:/93/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GB_AXES".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("GB_MATCH".into(), "QV1S0 {n}".into()), ("GB_PERCENT".into(), "QV2S0 {value}".into()), ("GB_PROGRESS".into(), "QV3S0".into()), ("GB_SERIES".into(), "QV4S0 | QV4S1".into()), ("GB_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(golden_batch().batch("B-24117").golden(vec![1.0, 1.0]).current(vec![0.9, 1.1]).progress(55.0).score(93))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(golden_batch().batch("B-24117").golden(vec![1.0, 1.0]).current(vec![0.9, 1.1]).progress(55.0).score(93))))
}

#[test]
fn golden_batch_overrides_copy() {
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
