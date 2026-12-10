//! 1878 NewPostsPill: generated from compose; renders and answers its checks.

use ely_social::{new_posts_pill};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(new_posts_pill().count(5).authors(vec!["Mara".into()]).on_reveal(move || said.set("reveal".into())))))
}

#[test]
fn new_posts_pill_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/5/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reveal").unwrap(), "missing {}; on screen: {:?}", "text:said:reveal", app.screen().texts());
}
