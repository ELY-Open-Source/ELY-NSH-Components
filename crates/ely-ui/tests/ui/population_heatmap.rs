//! 2435 PopulationHeatmap: generated from compose; renders and answers its checks.

use ely_gov::{population_heatmap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(population_heatmap().districts(vec!["Old Town".into()]).hours(vec!["08".into(), "12".into()]).values(vec![vec![12.0, 30.0]]).on_day(move |i: &u32| said.set(format!("day {i}").into())))))
}

#[test]
fn population_heatmap_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Old Town$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Old Town$/i", app.screen().texts());
    app.press("text:WEEKEND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:day 1").unwrap(), "missing {}; on screen: {:?}", "text:said:day 1", app.screen().texts());
}
