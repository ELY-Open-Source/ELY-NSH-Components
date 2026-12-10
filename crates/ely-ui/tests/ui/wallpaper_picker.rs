//! 1670 WallpaperPicker: generated from compose; renders and answers its checks.

use ely_car::{wallpaper_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wallpaper_picker().images(vec!["asset:/gallery/assets/panel.png".into()]).names(vec!["Dune".into()]).on_target(move |i: &u32| said.set(format!("target {i}").into())))))
}

#[test]
fn wallpaper_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:target 2").unwrap(), "missing {}; on screen: {:?}", "text:said:target 2", app.screen().texts());
}
