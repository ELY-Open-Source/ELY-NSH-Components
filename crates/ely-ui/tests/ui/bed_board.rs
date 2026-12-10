//! 0863 BedBoard: generated from compose; renders and answers its checks.

use ely_medical::{bed_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bed_board().beds(vec!["4A-01".into(), "4A-02".into()]).patients(vec!["Lie, I.".into(), "".into()]).states(vec![0, 1])))
}

#[test]
fn bed_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:4A-02").unwrap(), "missing {}; on screen: {:?}", "text:4A-02", app.screen().texts());
}
