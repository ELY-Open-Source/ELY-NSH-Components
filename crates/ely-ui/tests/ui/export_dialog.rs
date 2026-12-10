//! 1380 ExportDialog: generated from compose; renders and answers its checks.

use ely_audio::{export_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_dialog().open(true).name("night-drive").formats(vec!["WAV".into(), "FLAC".into()]).depths(vec!["16 bit".into(), "24 bit".into()]).on_export(move |e: &ely_audio::ExportDialogEvent| { if let ely_audio::ExportDialogEvent::Export(n, f, d) = e { said.set(format!("export {n} {f} {d}").into()) } })))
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
