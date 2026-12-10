//! 2057 SeoPanel: generated from compose; renders and answers its checks.

use ely_media::{seo_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seo_panel().title("Floods hit the coast").score(72.0))))
}

#[test]
fn seo_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/20\\/60/").unwrap(), "missing {}; on screen: {:?}", "text:/20\\/60/", app.screen().texts());
}
