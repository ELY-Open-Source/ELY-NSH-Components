//! 1214 ProfilerTimeline: generated from compose; renders and answers its checks.

use ely_devtools::{profiler_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(profiler_timeline().frames(vec![6.0, 12.0]).breakdown(vec![vec![3.0, 1.0, 2.0], vec![8.0, 2.0, 2.0]]).budget(10.0))))
}

#[test]
fn profiler_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Script$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Script$/i", app.screen().texts());
}
