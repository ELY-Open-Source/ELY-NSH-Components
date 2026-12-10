//! 1852 ReplyQuote: generated from compose; renders and answers its checks.

use ely_social::{reply_quote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reply_quote().author("Theo").quote("Bring the cables").on_clear(move || said.set("clear".into())))))
}

#[test]
fn reply_quote_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Cancel reply").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
