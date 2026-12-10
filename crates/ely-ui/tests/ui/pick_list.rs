//! 0727 PickList: generated from compose; renders and answers its checks.

use ely_logistics::{pick_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pick_list().skus(vec!["LAMP-OAK".into(), "RUG-SORA".into()]).bins(vec!["A-01".into(), "C-04".into()]).counts(vec!["× 2".into(), "× 1".into()]).on_change(move |n: &u32| said.set(format!("picked {n}").into()))))
}

#[test]
fn pick_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LAMP-OAK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:picked 1").unwrap(), "missing {}; on screen: {:?}", "text:said:picked 1", app.screen().texts());
}
