//! 1161 CodeViewer: generated from compose; renders and answers its checks.

use ely_devtools::{code_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_viewer().path("src/lib.rs").code("fn main() {}\nlet x = 1;").language("Rust").marked(vec![2])))
}

#[test]
fn code_viewer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SRC/LIB.RS").unwrap(), "missing {}; on screen: {:?}", "text:SRC/LIB.RS", app.screen().texts());
    assert!(app.screen().matches("text:Rust").unwrap(), "missing {}; on screen: {:?}", "text:Rust", app.screen().texts());
}
