//! 2472 IntersectionView: generated from compose; renders and answers its checks.

use ely_gov::{intersection_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(intersection_view().junction("5th and Main").approaches(vec!["North".into(), "East".into(), "South".into()]).queues(vec![8.0, 3.0, 5.0]).green(1))))
}

#[test]
fn intersection_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^5th and Main$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^5th and Main$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^East$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^East$/i", app.screen().texts());
}
