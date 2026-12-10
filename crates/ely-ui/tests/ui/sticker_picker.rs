//! 1858 StickerPicker: generated from compose; renders and answers its checks.

use ely_social::{sticker_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sticker_picker().packs(vec!["Cats".into(), "Robots".into()]).on_pack(move |i: &u32| said.set(format!("pack {i}").into())))))
}

#[test]
fn sticker_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ROBOTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pack 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pack 1", app.screen().texts());
}
