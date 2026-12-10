//! 1234 DataSeeder: generated from compose; renders and answers its checks.

use ely_devtools::{data_seeder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_seeder().tables(vec!["users".into()]).columns(vec!["email".into(), "name".into()]).on_seed(move |e: &ely_devtools::DataSeederEvent| { let ely_devtools::DataSeederEvent::Seed(t, r, c) = e; said.set(format!("seed {t} {r} {}", c.len()).into()) }))))
}

#[test]
fn data_seeder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:name").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:START SEEDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seed 0 100 1").unwrap(), "missing {}; on screen: {:?}", "text:said:seed 0 100 1", app.screen().texts());
}
