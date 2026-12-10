//! 2184 WorkshopUpload: generated from compose; renders and answers its checks.

use ely_game::{workshop_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workshop_upload().on_choose(move || said.set("choose".into())))))
}

#[test]
fn workshop_upload_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD FILES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose").unwrap(), "missing {}; on screen: {:?}", "text:said:choose", app.screen().texts());
}
