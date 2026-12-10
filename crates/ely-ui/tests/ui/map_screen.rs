//! 2125 MapScreen: generated from compose; renders and answers its checks.

use ely_game::{map_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(map_screen().region("Vale").places(vec!["Mill".into(), "Ford".into()]).on_travel(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn map_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FORD").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:FAST TRAVEL >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 1").unwrap(), "missing {}; on screen: {:?}", "text:said:go 1", app.screen().texts());
}
