//! 2602 BenchmarkLeaderboard: generated from compose; renders and answers its checks.

use ely_ai::{benchmark_leaderboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(benchmark_leaderboard().benchmarks(vec!["Math".into(), "Code".into()]).models(vec!["Atlas".into(), "Lumen".into()]).scores(vec![vec![81.0, 60.0], vec![74.0, 88.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn benchmark_leaderboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:81.0").unwrap(), "missing {}; on screen: {:?}", "text:81.0", app.screen().texts());
    app.press("text:/^2$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
