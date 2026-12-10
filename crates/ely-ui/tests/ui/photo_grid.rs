//! 1886 PhotoGrid: generated from compose; renders and answers its checks.

use ely_social::{photo_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_grid().images(vec!["a.png".into()]).captions(vec!["One".into()]).total(30).on_more(move || said.set("more".into())))))
}

#[test]
fn photo_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD MORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}
