//! 0886 PathologySlideViewer: generated from compose; renders and answers its checks.

use ely_medical::{pathology_slide_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pathology_slide_viewer().case("S26-0412 A1").before("asset:/gallery/assets/take1.png").after("asset:/gallery/assets/take2.png").on_zoom(move |i: &u32| { said.set(format!("zoom {i}").into()) })))
}

#[test]
fn pathology_slide_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:40×").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 3").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 3", app.screen().texts());
}
