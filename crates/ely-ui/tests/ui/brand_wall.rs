//! 0616 BrandWall: generated from compose; renders and answers its checks.

use ely_commerce::{brand_wall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(brand_wall().brands(vec!["NORD".into(), "FJELL".into()])))
}

#[test]
fn brand_wall_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:NORD").unwrap(), "missing {}; on screen: {:?}", "label:NORD", app.screen().texts());
    assert!(app.screen().matches("label:FJELL").unwrap(), "missing {}; on screen: {:?}", "label:FJELL", app.screen().texts());
}
