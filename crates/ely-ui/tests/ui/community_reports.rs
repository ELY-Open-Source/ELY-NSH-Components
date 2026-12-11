//! 2505 CommunityReports: generated from compose; renders and answers its checks.

use ely_gov::{community_reports};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_reports().titles(vec!["Drug dealing at car park".into()]).previews(vec!["Seen again tonight".into()]).times(vec!["21:40".into()]).unread(vec![2]).marks(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn community_reports_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Seen again tonight$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Seen again tonight$/i", app.screen().texts());
    app.press("text:/^Drug dealing at car park$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
