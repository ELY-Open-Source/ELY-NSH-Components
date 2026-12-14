//! 2571 EmbeddingStatus: generated from compose; renders and answers its checks.

use ely_nsh_ai::{embedding_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(embedding_status().done(50.0).total(200.0).figures(vec!["12".into(), "200".into(), "50".into(), "0".into()]).on_rebuild(move || said.set("rebuild".into())))))
}

#[test]
fn embedding_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Indexer Idle/i").unwrap(), "missing {}; on screen: {:?}", "label:/Indexer Idle/i", app.screen().texts());
    app.press("text:REBUILD INDEX").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rebuild").unwrap(), "missing {}; on screen: {:?}", "text:said:rebuild", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EM_FIGURES".into(), "QV0S0".into()), ("EM_IDLE".into(), "QV1S0".into()), ("EM_PERCENT".into(), "QV2S0 {value}".into()), ("EM_REBUILD".into(), "QV3S0".into()), ("EM_RUNNING".into(), "QV4S0".into()), ("EM_STATE".into(), "QV5S0".into()), ("EM_TERMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("EM_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(embedding_status().done(50.0).total(200.0).figures(vec!["12".into(), "200".into(), "50".into(), "0".into()]).on_rebuild(move || said.set("rebuild".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(embedding_status().done(50.0).total(200.0).figures(vec!["12".into(), "200".into(), "50".into(), "0".into()]).on_rebuild(move || said.set("rebuild".into())))))
}

#[test]
fn embedding_status_overrides_copy() {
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
