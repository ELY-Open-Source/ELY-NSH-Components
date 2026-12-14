//! 1315 ModMatrix: generated from compose; renders and answers its checks.

use ely_nsh_audio::{mod_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mod_matrix().sources(vec!["LFO 1".into()]).targets(vec!["Cutoff".into()]).routes(vec![]).on_add(move |e: &ely_nsh_audio::ModMatrixEvent| { if let ely_nsh_audio::ModMatrixEvent::Add(s, t, a) = e { said.set(format!("add {s} {t} {a}").into()) } }))))
}

#[test]
fn mod_matrix_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0 0 0.5").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0 0 0.5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MT_ADD".into(), "QV0S0".into()), ("MT_AMOUNT".into(), "QV1S0".into()), ("MT_AMOUNT_VALUE".into(), "QV2S0 {value}".into()), ("MT_CHECKED".into(), "QV3S0 {item}".into()), ("MT_COLUMNS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("MT_EMPTY".into(), "QV5S0".into()), ("MT_SOURCE".into(), "QV6S0".into()), ("MT_SOURCE_PICK".into(), "QV7S0".into()), ("MT_TABLE".into(), "QV8S0".into()), ("MT_TARGET".into(), "QV9S0".into()), ("MT_TARGET_PICK".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mod_matrix().sources(vec!["LFO 1".into()]).targets(vec!["Cutoff".into()]).routes(vec![]).on_add(move |e: &ely_nsh_audio::ModMatrixEvent| { if let ely_nsh_audio::ModMatrixEvent::Add(s, t, a) = e { said.set(format!("add {s} {t} {a}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mod_matrix().sources(vec!["LFO 1".into()]).targets(vec!["Cutoff".into()]).routes(vec![]).on_add(move |e: &ely_nsh_audio::ModMatrixEvent| { if let ely_nsh_audio::ModMatrixEvent::Add(s, t, a) = e { said.set(format!("add {s} {t} {a}").into()) } }))))
}

#[test]
fn mod_matrix_overrides_copy() {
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
