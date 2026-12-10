//! 1644 PoiCategories: generated from compose; renders and answers its checks.

use ely_car::{poi_categories};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(poi_categories().counts(vec!["4 nearby".into()]))))
}

#[test]
fn poi_categories_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/4 nearby/").unwrap(), "missing {}; on screen: {:?}", "text:/4 nearby/", app.screen().texts());
}
