//! 2044 MerchShelf: generated from compose; renders and answers its checks.

use ely_media::{MerchShelfEvent, merch_shelf};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(merch_shelf().names(vec!["Tee".into()]).sizes(vec!["S".into(), "M".into()]).on_add(move |e: &MerchShelfEvent| if let MerchShelfEvent::Add(i, s) = e { said.set(format!("add {i} {s}").into()) }))))
}

#[test]
fn merch_shelf_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:M").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD TO BAG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0 1", app.screen().texts());
}
