//! 1889 EditProfileForm: generated from compose; renders and answers its checks.

use ely_social::{edit_profile_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(edit_profile_form().name("Mara").handle("mara").on_save(move |v: &Vec<String>| said.set(format!("save {}", v[0]).into())))))
}

#[test]
fn edit_profile_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Mara").unwrap(), "missing {}; on screen: {:?}", "text:said:save Mara", app.screen().texts());
}
