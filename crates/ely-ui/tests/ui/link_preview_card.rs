//! 1866 LinkPreviewCard: generated from compose; renders and answers its checks.

use ely_social::{link_preview_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(link_preview_card().url("example.com/a").title("A page").on_open(move || said.set("open".into())))))
}

#[test]
fn link_preview_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/example\\.com\\/a/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
