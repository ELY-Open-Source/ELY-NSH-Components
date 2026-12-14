//! 1313 FilterSection: generated from compose; renders and answers its checks.

use ely_nsh_audio::{filter_section};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(filter_section().types(vec!["LP".into(), "HP".into(), "BP".into(), "Notch".into()]).values(vec![0.5, 0.3]).on_track(move |v: &bool| said.set(format!("track {v}").into())))))
}

#[test]
fn filter_section_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Key tracking").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track true").unwrap(), "missing {}; on screen: {:?}", "text:said:track true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FS_AMOUNT".into(), "QV0S0".into()), ("FS_CURVE".into(), "QV1S0".into()), ("FS_OFF".into(), "QV2S0".into()), ("FS_ON".into(), "QV3S0".into()), ("FS_TRACK".into(), "QV4S0".into()), ("FS_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 {freq} {q}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(filter_section().types(vec!["LP".into(), "HP".into(), "BP".into(), "Notch".into()]).values(vec![0.5, 0.3]).on_track(move |v: &bool| said.set(format!("track {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(filter_section().types(vec!["LP".into(), "HP".into(), "BP".into(), "Notch".into()]).values(vec![0.5, 0.3]).on_track(move |v: &bool| said.set(format!("track {v}").into())))))
}

#[test]
fn filter_section_overrides_copy() {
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
