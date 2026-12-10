//! 1817 NearbyCategories: generated from compose; renders and answers its checks.

use ely_travel::{nearby_categories};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nearby_categories())))
}

#[test]
fn nearby_categories_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Search nearby/i").unwrap(), "missing {}; on screen: {:?}", "label:/Search nearby/i", app.screen().texts());
}
