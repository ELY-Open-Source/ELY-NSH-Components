//! 2213 RemainingUsefulLife: generated from compose; renders and answers its checks.

use ely_industry::{remaining_useful_life};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remaining_useful_life().name("Bearing 6205").used(72.0).days(41.0).history(vec![0.9, 0.8, 0.7]).confidence(80.0))))
}

#[test]
fn remaining_useful_life_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Estimated RUL 41/").unwrap(), "missing {}; on screen: {:?}", "label:/Estimated RUL 41/", app.screen().texts());
    assert!(app.screen().matches("text:/80/").unwrap(), "missing {}; on screen: {:?}", "text:/80/", app.screen().texts());
}
