//! 1256 CodeMinimap: generated from compose; renders and answers its checks.

use ely_devtools::{code_minimap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(code_minimap().lines((1..=40).map(|i| SharedString::from(format!("line {i}"))).collect::<Vec<_>>()).window(10))))
}

#[test]
fn code_minimap_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/line 10/").unwrap(), "missing {}; on screen: {:?}", "text:/line 10/", app.screen().texts());
    assert!(!app.screen().matches("text:/line 11/").unwrap(), "still shows {}; on screen: {:?}", "text:/line 11/", app.screen().texts());
}
