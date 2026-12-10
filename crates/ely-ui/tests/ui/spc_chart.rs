//! 2242 SpcChart: generated from compose; renders and answers its checks.

use ely_industry::{spc_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spc_chart().means(vec![10.0, 10.2, 11.4]).ticks(vec!["1".into(), "2".into(), "3".into()]).limits(vec![11.0, 10.0, 9.0]).unit("mm"))))
}

#[test]
fn spc_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/SPC status Out of control/").unwrap(), "missing {}; on screen: {:?}", "label:/SPC status Out of control/", app.screen().texts());
}
