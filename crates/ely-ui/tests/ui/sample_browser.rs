//! 1343 SampleBrowser: generated from compose; renders and answers its checks.

use ely_nsh_audio::{sample_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_browser().names(vec!["Kick 01".into(), "Clap 03".into()]).lengths(vec!["0.4 s".into(), "0.6 s".into()]).peaks(vec![vec![0.9, 0.1], vec![0.6, 0.3]]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn sample_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/clap 03/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:USE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 1").unwrap(), "missing {}; on screen: {:?}", "text:said:use 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_ACTIONS".into(), "QV0S0".into()), ("SB_EMPTY".into(), "QV1S0".into()), ("SB_KEYS".into(), "QV2S0 | QV2S1".into()), ("SB_LIST".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_browser().names(vec!["Kick 01".into(), "Clap 03".into()]).lengths(vec!["0.4 s".into(), "0.6 s".into()]).peaks(vec![vec![0.9, 0.1], vec![0.6, 0.3]]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_browser().names(vec!["Kick 01".into(), "Clap 03".into()]).lengths(vec!["0.4 s".into(), "0.6 s".into()]).peaks(vec![vec![0.9, 0.1], vec![0.6, 0.3]]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn sample_browser_overrides_copy() {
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
