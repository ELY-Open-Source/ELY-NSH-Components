//! 0361 QuoteHeader: generated from compose; renders and answers its checks.

use ely_finance::{quote_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quote_header().symbol("AAPL").name("Apple").values(vec![189.3, 1.25, 187.0, 190.1, 186.4, 52.1]).trend(vec![187.0, 188.2, 189.3])))
}

#[test]
fn quote_header_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL").unwrap(), "missing {}; on screen: {:?}", "text:AAPL", app.screen().texts());
    assert!(app.screen().matches("text:LAST").unwrap(), "missing {}; on screen: {:?}", "text:LAST", app.screen().texts());
    assert!(app.screen().matches("text:190.10").unwrap(), "missing {}; on screen: {:?}", "text:190.10", app.screen().texts());
}
