//! 1383 MetadataEditor: generated from compose; renders and answers its checks.

use ely_audio::{metadata_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(metadata_editor().values(vec!["Night Drive".into(), "Halden".into()]).genres(vec!["Pop".into(), "Ambient".into()]).on_save(move |e: &ely_audio::MetadataEditorEvent| { let ely_audio::MetadataEditorEvent::Save(v, g) = e; said.set(format!("save {} {g}", v.len()).into()) }))))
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
