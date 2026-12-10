//! 1905 ThreadView: generated from compose; renders and answers its checks.

use ely_social::{thread_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thread_view().author("Ines").root("Kit list?").replies(vec!["Rope".into()]).authors(vec!["Theo".into()]).times(vec!["10:01".into()]).on_close(move || said.set("close".into())))))
}

#[test]
fn thread_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Close thread").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}
