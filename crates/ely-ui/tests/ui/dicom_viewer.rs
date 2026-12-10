//! 0880 DicomViewer: generated from compose; renders and answers its checks.

use ely_medical::{dicom_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dicom_viewer().series("CT CHEST").slices(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into()))))
}

#[test]
fn dicom_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MEASURE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 3").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 3", app.screen().texts());
}
