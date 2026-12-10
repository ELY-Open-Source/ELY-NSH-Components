//! 1800 CarRentalSearch: generated from compose; renders and answers its checks.

use ely_travel::{car_rental_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_rental_search().place("Faro Airport").on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn car_rental_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEARCH CARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search Faro Airport").unwrap(), "missing {}; on screen: {:?}", "text:said:search Faro Airport", app.screen().texts());
}
