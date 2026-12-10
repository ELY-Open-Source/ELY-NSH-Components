//! 0591 ProductGallery: generated from compose; renders and answers its checks.

use ely_commerce::{product_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_gallery().images(vec!["a.png".into(), "b.png".into(), "c.png".into()]).captions(vec!["FRONT".into(), "SIDE".into(), "BACK".into()]).on_change(move |i: &u32| said.set(format!("shot {i}").into()))))
}

#[test]
fn product_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:BACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shot 2").unwrap(), "missing {}; on screen: {:?}", "text:said:shot 2", app.screen().texts());
}
