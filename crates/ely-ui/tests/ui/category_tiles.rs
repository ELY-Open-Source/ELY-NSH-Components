//! 0615 CategoryTiles: generated from compose; renders and answers its checks.

use ely_commerce::{category_tiles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_tiles().images(vec!["a.png".into(), "b.png".into()]).names(vec!["HOME".into(), "GARDEN".into()])))
}

#[test]
fn category_tiles_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHOP BY CATEGORY").unwrap(), "missing {}; on screen: {:?}", "text:SHOP BY CATEGORY", app.screen().texts());
}
