//! 2015 ThumbnailPicker: generated from compose; renders and answers its checks.

use ely_media::{thumbnail_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thumbnail_picker().frames(vec!["a.png".into(), "b.png".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn thumbnail_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/2/ >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
