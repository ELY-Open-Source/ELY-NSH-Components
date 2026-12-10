//! 2218 AssetHierarchy: generated from compose; renders and answers its checks.

use ely_industry::{asset_hierarchy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_hierarchy().rows(vec![vec!["North site".into(), "Site".into(), "Running".into()], vec!["Area 2".into(), "Area".into(), "Running".into()]]).depths(vec![0, 1]))))
}

#[test]
fn asset_hierarchy_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^North site$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^North site$/i", app.screen().texts());
    assert!(app.screen().matches("text:KIND").unwrap(), "missing {}; on screen: {:?}", "text:KIND", app.screen().texts());
}
