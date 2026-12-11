//! 2439 GridManagerList: generated from compose; renders and answers its checks.

use ely_gov::{grid_manager_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_manager_list().names(vec!["Zhou Min".into()]).grids(vec!["Grid 12".into()]).states(vec![1]).cases(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn grid_manager_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Grid 12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Grid 12$/i", app.screen().texts());
    assert!(app.screen().matches("text:At a case").unwrap(), "missing {}; on screen: {:?}", "text:At a case", app.screen().texts());
    app.press("text:/^Grid 12$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
