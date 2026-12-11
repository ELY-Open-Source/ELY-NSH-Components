//! 2406 TerminalLoading: generated from compose; renders and answers its checks.

use ely_energy::{terminal_loading};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terminal_loading().trucks(vec!["TRK 48".into()]).starts(vec![2]).hours(vec![1]).on_call(move || said.set("call".into())))))
}

#[test]
fn terminal_loading_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL NEXT TRUCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}
