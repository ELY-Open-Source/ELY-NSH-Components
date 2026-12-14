//! 1993 ParentalRating: generated from compose; renders and answers its checks.

use ely_nsh_media::{parental_rating};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_rating().rating("PG-13").board("MPA").reasons(vec!["Peril".into()]))))
}

#[test]
fn parental_rating_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PERIL").unwrap(), "missing {}; on screen: {:?}", "text:PERIL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_ANNOUNCE".into(), "QV0S0 {rating} {board}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_rating().rating("PG-13").board("MPA").reasons(vec!["Peril".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_rating().rating("PG-13").board("MPA").reasons(vec!["Peril".into()]))))
}

#[test]
fn parental_rating_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
