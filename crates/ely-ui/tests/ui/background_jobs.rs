//! 2563 BackgroundJobs: generated from compose; renders and answers its checks.

use ely_ai::{background_jobs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(background_jobs().jobs(vec!["Index docs".into()]).progress(vec![0.4]).states(vec![1]).etas(vec![90.0]))))
}

#[test]
fn background_jobs_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Index docs/i").unwrap(), "missing {}; on screen: {:?}", "text:/Index docs/i", app.screen().texts());
}
