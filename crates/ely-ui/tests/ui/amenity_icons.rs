//! 1796 AmenityIcons: generated from compose; renders and answers its checks.

use ely_travel::{amenity_icons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(amenity_icons().amenities(vec!["Free wifi".into()]).available(vec![0]))))
}

#[test]
fn amenity_icons_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/free wifi/i").unwrap(), "missing {}; on screen: {:?}", "text:/free wifi/i", app.screen().texts());
}
