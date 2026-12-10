//! 0723 BinLocationGrid: generated from compose; renders and answers its checks.

use ely_logistics::{bin_location_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bin_location_grid().aisles(vec!["A".into(), "B".into()]).bins(vec![vec!["A-01".into(), "A-02".into()], vec!["B-01".into()]]).contents(vec![vec!["LAMP × 12".into(), "".into()], vec!["".into()]])))
}

#[test]
fn bin_location_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:A-01").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:LAMP × 12").unwrap(), "missing {}; on screen: {:?}", "text:LAMP × 12", app.screen().texts());
}
