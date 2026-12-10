//! 2167 TilePalette: generated from compose; renders and answers its checks.

use ely_game::{tile_palette};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tile_palette().tiles(vec!["Grass".into(), "Sand".into()]).sets(vec!["Field".into()]))))
}

#[test]
fn tile_palette_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NONE SELECTED").unwrap(), "missing {}; on screen: {:?}", "text:NONE SELECTED", app.screen().texts());
    assert!(app.screen().matches("text:TILE PALETTE").unwrap(), "missing {}; on screen: {:?}", "text:TILE PALETTE", app.screen().texts());
}
