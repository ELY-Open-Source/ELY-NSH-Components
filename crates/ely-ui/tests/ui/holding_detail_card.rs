//! 0404 HoldingDetailCard: generated from compose; renders and answers its checks.

use ely_finance::{holding_detail_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(holding_detail_card().symbol("AAPL").value("18,930").change("+26%").on_close(move || said.set("close".into()))))
}

#[test]
fn holding_detail_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18,930").unwrap(), "missing {}; on screen: {:?}", "text:18,930", app.screen().texts());
    app.press("text:CLOSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}
