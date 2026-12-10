//! 1215 RumVitals: generated from compose; renders and answers its checks.

use ely_devtools::{rum_vitals};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(rum_vitals().vitals(vec![2100.0, 350.0, 0.3]).previous(vec![2300.0, 300.0, 0.2]).pages(vec!["/".into()]).samples(vec![vec![1800.0, 2400.0, 3000.0]]))))
}

#[test]
fn rum_vitals_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:GOOD").unwrap(), "missing {}; on screen: {:?}", "text:GOOD", app.screen().texts());
    assert!(app.screen().matches("text:POOR").unwrap(), "missing {}; on screen: {:?}", "text:POOR", app.screen().texts());
    assert!(app.screen().matches("text:-200").unwrap(), "missing {}; on screen: {:?}", "text:-200", app.screen().texts());
}
