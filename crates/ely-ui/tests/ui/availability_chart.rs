//! 2330 AvailabilityChart: generated from compose; renders and answers its checks.

use ely_energy::{availability_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(availability_chart().availability(0.974).days(vec!["Mon".into()]).hours(vec![vec![22.0], vec![1.5], vec![0.5]]))))
}

#[test]
fn availability_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Monthly availability/i").unwrap(), "missing {}; on screen: {:?}", "label:/Monthly availability/i", app.screen().texts());
}
