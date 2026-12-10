//! 1990 SeasonPicker: generated from compose; renders and answers its checks.

use ely_media::{season_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_picker().seasons(vec!["Season 1".into(), "Season 2".into()]).years(vec!["2023".into(), "2024".into()]).counts(vec![8, 10]))))
}

#[test]
fn season_picker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/8/").unwrap(), "missing {}; on screen: {:?}", "text:/8/", app.screen().texts());
}
