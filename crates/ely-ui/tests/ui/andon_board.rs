//! 2238 AndonBoard: generated from compose; renders and answers its checks.

use ely_industry::{andon_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(andon_board().stations(vec!["Weld 2".into()]).calls(vec![3]).messages(vec!["Line 3 stopped".into()]))))
}

#[test]
fn andon_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Weld 2").unwrap(), "missing {}; on screen: {:?}", "label:Weld 2", app.screen().texts());
    assert!(app.screen().matches("text:Stop").unwrap(), "missing {}; on screen: {:?}", "text:Stop", app.screen().texts());
}
