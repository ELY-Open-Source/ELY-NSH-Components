//! 2461 CasualtyCount: generated from compose; renders and answers its checks.

use ely_gov::{casualty_count};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(casualty_count().counts(vec![0, 14, 3, 120]).areas(vec!["Riverside".into()]).by_area(vec![vec![0.0], vec![14.0], vec![3.0], vec![120.0]]).updated("10:30"))))
}

#[test]
fn casualty_count_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Riverside$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Riverside$/i", app.screen().texts());
    assert!(app.screen().matches("text:/10:30/i").unwrap(), "missing {}; on screen: {:?}", "text:/10:30/i", app.screen().texts());
}
