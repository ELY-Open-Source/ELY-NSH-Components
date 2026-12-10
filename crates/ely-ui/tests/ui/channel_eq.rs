//! 1310 ChannelEq: generated from compose; renders and answers its checks.

use ely_audio::{channel_eq};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_eq().bands(vec!["Low".into(), "Mid".into(), "High mid".into(), "High".into()]).values(vec![0.1, 0.0, 0.4, 0.2, 0.6, -0.1, 0.9, 0.3]).spectrum(vec![0.5, 0.6, 0.4]))))
}

#[test]
fn channel_eq_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1K/i").unwrap(), "missing {}; on screen: {:?}", "text:/1K/i", app.screen().texts());
}
