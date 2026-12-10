//! 1764 PlatformInfo: generated from compose; renders and answers its checks.

use ely_travel::{platform_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(platform_info().platform("4").towards("Airport"))))
}

#[test]
fn platform_info_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/airport/i").unwrap(), "missing {}; on screen: {:?}", "text:/airport/i", app.screen().texts());
}
