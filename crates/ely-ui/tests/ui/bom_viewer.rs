//! 2231 BomViewer: generated from compose; renders and answers its checks.

use ely_industry::{bom_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bom_viewer().product("Pump PX-40").revision("Rev C").rows(vec![vec!["Housing".into(), "1".into(), "ea".into()]]).depths(vec![0]))))
}

#[test]
fn bom_viewer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Housing$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Housing$/i", app.screen().texts());
    assert!(app.screen().matches("text:/Rev C/i").unwrap(), "missing {}; on screen: {:?}", "text:/Rev C/i", app.screen().texts());
}
