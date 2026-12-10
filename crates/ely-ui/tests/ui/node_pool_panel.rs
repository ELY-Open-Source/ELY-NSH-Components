//! 1240 NodePoolPanel: generated from compose; renders and answers its checks.

use ely_devtools::{node_pool_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_pool_panel().pools(vec!["default".into(), "gpu".into()]).machines(vec!["e2".into(), "a2".into()]).counts(vec![3, 2]).limit(10).on_save(move |e: &ely_devtools::NodePoolPanelEvent| { let ely_devtools::NodePoolPanelEvent::Save(p, n, a, lo, hi) = e; said.set(format!("save {p} {n} {a} {lo} {hi}").into()) }))))
}

#[test]
fn node_pool_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GPU").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:APPLY POOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1 2 false 1 5").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1 2 false 1 5", app.screen().texts());
}
