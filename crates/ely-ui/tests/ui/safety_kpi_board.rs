//! 2275 SafetyKpiBoard: generated from compose; renders and answers its checks.

use ely_industry::{safety_kpi_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_kpi_board().days(214).figures(vec!["0.8".into(), "0.2".into(), "41".into()]).trend(vec![2.0, 1.0, 0.0]))))
}

#[test]
fn safety_kpi_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Days without LTI/").unwrap(), "missing {}; on screen: {:?}", "label:/Days without LTI/", app.screen().texts());
    assert!(app.screen().matches("text:41").unwrap(), "missing {}; on screen: {:?}", "text:41", app.screen().texts());
}
