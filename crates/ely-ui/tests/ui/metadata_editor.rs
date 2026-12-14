//! 1383 MetadataEditor: generated from compose; renders and answers its checks.

use ely_nsh_audio::{metadata_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(metadata_editor().values(vec!["Night Drive".into(), "Halden".into()]).genres(vec!["Pop".into(), "Ambient".into()]).on_save(move |e: &ely_nsh_audio::MetadataEditorEvent| { let ely_nsh_audio::MetadataEditorEvent::Save(v, g) = e; said.set(format!("save {} {g}", v.len()).into()) }))))
}

#[test]
fn metadata_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AMBIENT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE TAGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 2 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 2 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MD_ALBUM".into(), "QV0S0".into()), ("MD_ARTIST".into(), "QV1S0".into()), ("MD_FAILED".into(), "QV2S0".into()), ("MD_GENRE".into(), "QV3S0".into()), ("MD_ISRC".into(), "QV4S0".into()), ("MD_NOTE".into(), "QV5S0".into()), ("MD_SAVE".into(), "QV6S0".into()), ("MD_TITLE".into(), "QV7S0".into()), ("MD_TRACK".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(metadata_editor().values(vec!["Night Drive".into(), "Halden".into()]).genres(vec!["Pop".into(), "Ambient".into()]).on_save(move |e: &ely_nsh_audio::MetadataEditorEvent| { let ely_nsh_audio::MetadataEditorEvent::Save(v, g) = e; said.set(format!("save {} {g}", v.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(metadata_editor().values(vec!["Night Drive".into(), "Halden".into()]).genres(vec!["Pop".into(), "Ambient".into()]).on_save(move |e: &ely_nsh_audio::MetadataEditorEvent| { let ely_nsh_audio::MetadataEditorEvent::Save(v, g) = e; said.set(format!("save {} {g}", v.len()).into()) }))))
}

#[test]
fn metadata_editor_overrides_copy() {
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
