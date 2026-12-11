//! 2402 LeakDetection: generated from compose; renders and answers its checks.

use ely_energy::{leak_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(leak_detection().site(vec!["KP 118.4".into()]).on_patrol(move || said.set("patrol".into())))))
}

#[test]
fn leak_detection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:KP 118.4").unwrap(), "missing {}; on screen: {:?}", "text:KP 118.4", app.screen().texts());
    app.press("text:DISPATCH PATROL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:patrol").unwrap(), "missing {}; on screen: {:?}", "text:said:patrol", app.screen().texts());
}
