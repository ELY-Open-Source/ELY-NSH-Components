//! 1470 ShareLinkDialog: generated from compose; renders and answers its checks.

use ely_video::{share_link_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(share_link_dialog().link("https://review.example/h3").on_downloads(move |v: &bool| said.set(format!("downloads {v}").into())))))
}

#[test]
fn share_link_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Allow downloads/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:downloads true").unwrap(), "missing {}; on screen: {:?}", "text:said:downloads true", app.screen().texts());
}
