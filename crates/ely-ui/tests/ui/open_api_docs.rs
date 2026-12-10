//! 1220 OpenApiDocs: generated from compose; renders and answers its checks.

use ely_devtools::{open_api_docs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(open_api_docs().tags(vec!["Users".into()]).endpoints(vec!["GET /users".into(), "POST /users".into()]).members(vec![0, 0]).summaries(vec!["Lists users".into(), "Adds a user".into()]).examples(vec!["[]".into(), "{}".into()]).on_select(move |i: &u32| said.set(format!("doc {i}").into())))))
}

#[test]
fn open_api_docs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^post .users$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Adds a user").unwrap(), "missing {}; on screen: {:?}", "text:Adds a user", app.screen().texts());
    assert!(app.screen().matches("text:said:doc 1").unwrap(), "missing {}; on screen: {:?}", "text:said:doc 1", app.screen().texts());
}
