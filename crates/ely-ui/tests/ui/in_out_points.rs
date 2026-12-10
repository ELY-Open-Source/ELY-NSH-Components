//! 1392 InOutPoints: generated from compose; renders and answers its checks.

use ely_video::{in_out_points};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(in_out_points().duration(20.0).points(vec![2.0, 8.0]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn in_out_points_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:6.00 s").unwrap(), "missing {}; on screen: {:?}", "text:6.00 s", app.screen().texts());
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
