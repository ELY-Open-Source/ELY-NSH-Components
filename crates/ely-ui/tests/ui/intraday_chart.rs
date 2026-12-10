//! 0368 IntradayChart: generated from compose; renders and answers its checks.

use ely_finance::{intraday_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(intraday_chart().prices(vec![187.0, 188.5, 189.3]).vwap(vec![187.0, 187.8, 188.3]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[test]
fn intraday_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Last price 189.30").unwrap(), "missing {}; on screen: {:?}", "label:Last price 189.30", app.screen().texts());
    app.press("text:5D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 1").unwrap(), "missing {}; on screen: {:?}", "text:said:range 1", app.screen().texts());
}
