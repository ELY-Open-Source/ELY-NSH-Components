//! 1381 StemExport: generated from compose; renders and answers its checks.

use ely_nsh_audio::{stem_export};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stem_export().stems(vec!["Drums".into(), "Bass".into()]).chosen(vec!["Drums".into()]).formats(vec!["WAV".into(), "FLAC".into()]).on_export(move |f: &u32| said.set(format!("export {f}").into())))))
}

#[test]
fn stem_export_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLAC").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RENDER STEMS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export 1").unwrap(), "missing {}; on screen: {:?}", "text:said:export 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SX_FORMAT".into(), "QV0S0".into()), ("SX_GO".into(), "QV1S0".into()), ("SX_PERCENT".into(), "QV2S0 {value}".into()), ("SX_PROGRESS".into(), "QV3S0".into()), ("SX_STEMS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stem_export().stems(vec!["Drums".into(), "Bass".into()]).chosen(vec!["Drums".into()]).formats(vec!["WAV".into(), "FLAC".into()]).on_export(move |f: &u32| said.set(format!("export {f}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stem_export().stems(vec!["Drums".into(), "Bass".into()]).chosen(vec!["Drums".into()]).formats(vec!["WAV".into(), "FLAC".into()]).on_export(move |f: &u32| said.set(format!("export {f}").into())))))
}

#[test]
fn stem_export_overrides_copy() {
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
