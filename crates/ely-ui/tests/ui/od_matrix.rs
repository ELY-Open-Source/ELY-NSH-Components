//! 2486 OdMatrix: generated from compose; renders and answers its checks.

use ely_gov::{od_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(od_matrix().zones(vec!["North".into(), "Centre".into()]).trips(vec![vec![0.0, 1200.0], vec![900.0, 0.0]]))))
}

#[test]
fn od_matrix_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^1200$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^1200$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Centre$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Centre$/i", app.screen().texts());
}
