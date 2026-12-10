//! 0598 ProductDescription: generated from compose; renders and answers its checks.

use ely_commerce::{product_description};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_description().text("A LAMP.").lines(3).highlights(vec!["DIMMABLE".into(), "OAK BASE".into()])))
}

#[test]
fn product_description_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OAK BASE").unwrap(), "missing {}; on screen: {:?}", "text:OAK BASE", app.screen().texts());
}
