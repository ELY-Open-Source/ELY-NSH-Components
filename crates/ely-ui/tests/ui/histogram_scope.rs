//! 1412 HistogramScope: generated from compose; renders and answers its checks.

use ely_video::{histogram_scope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(histogram_scope().values(vec![vec![4.0, 9.0], vec![3.0, 8.0], vec![5.0, 7.0]]).bands(vec!["Low".into(), "High".into()]).clipped(vec!["0.4%".into(), "2.1%".into()]))))
}

#[test]
fn histogram_scope_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2.1%").unwrap(), "missing {}; on screen: {:?}", "text:2.1%", app.screen().texts());
}
