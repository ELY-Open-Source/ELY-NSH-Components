//! 1159 RepoHeader: generated from compose; renders and answers its checks.

use ely_devtools::{repo_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(repo_header().name("acme/ely").description("A ruled toolkit").counts(vec![12, 3, 4, 2]).clone("https://git.acme.dev/acme/ely.git").on_fork(move || said.set("fork".into()))))
}

#[test]
fn repo_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ACME/ELY").unwrap(), "missing {}; on screen: {:?}", "text:ACME/ELY", app.screen().texts());
    app.press("text:FORK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fork").unwrap(), "missing {}; on screen: {:?}", "text:said:fork", app.screen().texts());
}
