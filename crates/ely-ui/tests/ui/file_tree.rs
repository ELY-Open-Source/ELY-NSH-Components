//! 1160 FileTree: generated from compose; renders and answers its checks.

use ely_devtools::{file_tree};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(file_tree().names(vec!["src".into(), "main.rs".into(), "Cargo.toml".into()]).depths(vec![0, 1, 0]).sizes(vec!["".into(), "2 KB".into(), "1 KB".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn file_tree_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CARGO.TOML").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 2").unwrap(), "missing {}; on screen: {:?}", "text:said:open 2", app.screen().texts());
}
