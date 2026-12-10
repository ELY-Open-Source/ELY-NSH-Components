//! 1089 UserProfileDrawer: generated from compose; renders and answers its checks.

use ely_saas::{user_profile_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(user_profile_drawer().open(true).name("Ana Berg").facts(vec!["ana@nord.io".into()]).on_deactivate(move || said.set("deactivate".into()))))
}

#[test]
fn user_profile_drawer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ana@nord.io").unwrap(), "missing {}; on screen: {:?}", "text:ana@nord.io", app.screen().texts());
    app.press("text:DEACTIVATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deactivate").unwrap(), "missing {}; on screen: {:?}", "text:said:deactivate", app.screen().texts());
}
