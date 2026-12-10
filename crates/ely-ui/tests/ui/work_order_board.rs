//! 2224 WorkOrderBoard: generated from compose; renders and answers its checks.

use ely_industry::{work_order_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_order_board().cards(vec!["WO-881 Brackets".into()]).lanes(vec![0]))))
}

#[test]
fn work_order_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/WO-881/").unwrap(), "missing {}; on screen: {:?}", "text:/WO-881/", app.screen().texts());
    assert!(app.screen().matches("text:RELEASED").unwrap(), "missing {}; on screen: {:?}", "text:RELEASED", app.screen().texts());
}
