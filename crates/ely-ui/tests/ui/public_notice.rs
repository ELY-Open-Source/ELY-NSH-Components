//! 2521 PublicNotice: generated from compose; renders and answers its checks.

use ely_gov::{public_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_notice().titles(vec!["Rezoning of Lot 14".into(), "New bus depot".into()]).bodies(vec!["From farmland to parkland.".into(), "Depot on Quay St.".into()]).dates(vec!["Dec 1".into(), "Dec 5".into()]).deadlines(vec![0.0, 0.0]))))
}

#[test]
fn public_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^From farmland to parkland.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^From farmland to parkland.$/i", app.screen().texts());
    app.press("text:/^New bus depot$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Depot on Quay St.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Depot on Quay St.$/i", app.screen().texts());
}
