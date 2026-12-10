//! 2253 SupplierQuality: generated from compose; renders and answers its checks.

use ely_industry::{supplier_quality};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supplier_quality().suppliers(vec!["Acme".into()]).scores(vec![vec![90.0, 80.0, 70.0, 85.0]]).ppm(vec!["120 ppm".into()]))))
}

#[test]
fn supplier_quality_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^120 ppm$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^120 ppm$/i", app.screen().texts());
}
