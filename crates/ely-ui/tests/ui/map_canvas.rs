//! 1805 MapCanvas: generated from compose; renders and answers its checks.

use ely_travel::{map_canvas};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(map_canvas().coords("51.5072, -0.1276").zoom(12.0))))
}

#[test]
fn map_canvas_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/51\\.5072/").unwrap(), "missing {}; on screen: {:?}", "text:/51\\.5072/", app.screen().texts());
}
