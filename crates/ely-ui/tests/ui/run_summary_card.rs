//! 2561 RunSummaryCard: generated from compose; renders and answers its checks.

use ely_ai::{run_summary_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(run_summary_card().title("Run 42").outcome("Done").figures(vec!["9".into(), "14".into(), "48K".into(), "$0.31".into(), "4:05".into()]).summary("Booked two seats.").on_open(move || said.set("open".into())))))
}

#[test]
fn run_summary_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$0.31").unwrap(), "missing {}; on screen: {:?}", "text:$0.31", app.screen().texts());
    app.press("text:OPEN TRACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
