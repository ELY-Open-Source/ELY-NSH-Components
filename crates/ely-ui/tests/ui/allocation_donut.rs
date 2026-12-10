//! 0401 AllocationDonut: generated from compose; renders and answers its checks.

use ely_finance::{allocation_donut};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(allocation_donut().slices(vec!["EQUITY".into(), "BONDS".into()]).values(vec![60.0, 40.0]).total("100%")))
}

#[test]
fn allocation_donut_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Allocation legend").unwrap(), "missing {}; on screen: {:?}", "label:Allocation legend", app.screen().texts());
}
