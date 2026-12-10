//! 1361 ParametricEq: generated from compose; renders and answers its checks.

use ely_audio::{parametric_eq};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parametric_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).widths(vec![0.7, 1.4, 2.5, 0.7]))))
}

#[test]
fn parametric_eq_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH MID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:2.50").unwrap(), "missing {}; on screen: {:?}", "text:2.50", app.screen().texts());
}
