//! 1475 ExportPresetList: generated from compose; renders and answers its checks.

use ely_video::{export_preset_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(export_preset_list().presets(vec!["H.264 1080p".into(), "ProRes HQ".into()]).details(vec!["Web".into(), "Master".into()]).on_export(move |i: &u32| said.set(format!("export {i}").into())))))
}

#[test]
fn export_preset_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export 0").unwrap(), "missing {}; on screen: {:?}", "text:said:export 0", app.screen().texts());
}
