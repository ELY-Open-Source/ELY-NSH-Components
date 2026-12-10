//! 1590 TemplateGallery: generated from compose; renders and answers its checks.

use ely_home::{template_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(template_gallery().templates(vec!["Welcome home".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn template_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/welcome home/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 0").unwrap(), "missing {}; on screen: {:?}", "text:said:use 0", app.screen().texts());
}
