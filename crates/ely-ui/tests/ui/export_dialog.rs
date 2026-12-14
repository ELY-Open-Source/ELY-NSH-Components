//! 1380 ExportDialog: generated from compose; renders and answers its checks.

use ely_nsh_audio::{export_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_dialog().open(true).name("night-drive").formats(vec!["WAV".into(), "FLAC".into()]).depths(vec!["16 bit".into(), "24 bit".into()]).on_export(move |e: &ely_nsh_audio::ExportDialogEvent| { if let ely_nsh_audio::ExportDialogEvent::Export(n, f, d) = e { said.set(format!("export {n} {f} {d}").into()) } })))
}

#[test]
fn export_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLAC").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:EXPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export night-drive 1 0").unwrap(), "missing {}; on screen: {:?}", "text:said:export night-drive 1 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EX_CANCEL".into(), "QV0S0".into()), ("EX_DEPTH".into(), "QV1S0".into()), ("EX_FORMAT".into(), "QV2S0".into()), ("EX_GO".into(), "QV3S0".into()), ("EX_NAME".into(), "QV4S0".into()), ("EX_NAME_HINT".into(), "QV5S0".into()), ("EX_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_dialog().open(true).name("night-drive").formats(vec!["WAV".into(), "FLAC".into()]).depths(vec!["16 bit".into(), "24 bit".into()]).on_export(move |e: &ely_nsh_audio::ExportDialogEvent| { if let ely_nsh_audio::ExportDialogEvent::Export(n, f, d) = e { said.set(format!("export {n} {f} {d}").into()) } })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_dialog().open(true).name("night-drive").formats(vec!["WAV".into(), "FLAC".into()]).depths(vec!["16 bit".into(), "24 bit".into()]).on_export(move |e: &ely_nsh_audio::ExportDialogEvent| { if let ely_nsh_audio::ExportDialogEvent::Export(n, f, d) = e { said.set(format!("export {n} {f} {d}").into()) } })))
}

#[test]
fn export_dialog_overrides_copy() {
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
