//! 2179 FpsCounter: generated from compose; renders and answers its checks.

use ely_game::{fps_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fps_counter().fps(118.0).times(vec![6.0, 7.5, 8.0]).budget(10.0))))
}

#[test]
fn fps_counter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/118/").unwrap(), "missing {}; on screen: {:?}", "label:/118/", app.screen().texts());
    assert!(app.screen().matches("text:/10\\.00/").unwrap(), "missing {}; on screen: {:?}", "text:/10\\.00/", app.screen().texts());
}
