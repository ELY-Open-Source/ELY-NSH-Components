//! 1171 ConflictResolver: generated from compose; renders and answers its checks.

use ely_devtools::{conflict_resolver};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(conflict_resolver().path("a.rs").ours(vec!["let x = 1;".into()]).theirs(vec!["let x = 2;".into()]).on_resolve(move |e: &ely_devtools::ConflictResolverEvent| { let ely_devtools::ConflictResolverEvent::Resolve(c, t) = e; said.set(format!("resolve {c} {}", t.lines().count()).into()) }))))
}

#[test]
fn conflict_resolver_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Keep both").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:MARK RESOLVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve 2 2").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve 2 2", app.screen().texts());
}
