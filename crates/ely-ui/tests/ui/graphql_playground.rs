//! 1221 GraphqlPlayground: generated from compose; renders and answers its checks.

use ely_devtools::{graphql_playground};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(graphql_playground().operations(vec!["Me".into()]).queries(vec!["{ me { id } }".into()]).result("{}").on_run(move |q: &String| said.set(format!("run {}", q.len()).into())))))
}

#[test]
fn graphql_playground_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN QUERY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 13").unwrap(), "missing {}; on screen: {:?}", "text:said:run 13", app.screen().texts());
}
