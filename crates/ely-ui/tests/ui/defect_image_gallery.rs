//! 2252 DefectImageGallery: generated from compose; renders and answers its checks.

use ely_industry::{defect_image_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_image_gallery().images(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Scratch".into()]).kinds(vec!["Scratch".into(), "Dent".into()]).on_filter(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[test]
fn defect_image_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kinds 1").unwrap(), "missing {}; on screen: {:?}", "text:said:kinds 1", app.screen().texts());
}
