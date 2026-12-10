//! 1847 ImageMessage: generated from compose; renders and answers its checks.

use ely_social::{image_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(image_message().caption("The view").ratio(1.5).on_open(move || said.set("open".into())))))
}

#[test]
fn image_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW PHOTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
