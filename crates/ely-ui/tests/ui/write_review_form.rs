//! 0657 WriteReviewForm: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{write_review_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(write_review_form().product("LAMP").max(500)))
}

#[test]
fn write_review_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:POST REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Select a star rating before posting.").unwrap(), "missing {}; on screen: {:?}", "text:Select a star rating before posting.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WR_HEADLINE".into(), "QV0S0".into()), ("WR_HEADLINE_HINT".into(), "QV1S0".into()), ("WR_NEED_STARS".into(), "QV2S0".into()), ("WR_REVIEW".into(), "QV3S0".into()), ("WR_REVIEW_HINT".into(), "QV4S0".into()), ("WR_STAR".into(), "QV5S0 {n} {total}".into()), ("WR_STARS".into(), "QV6S0".into()), ("WR_STARS_OF".into(), "QV7S0 {n} {total}".into()), ("WR_SUBMIT".into(), "QV8S0".into()), ("WR_TITLE".into(), "QV9S0 {product}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(write_review_form().product("LAMP").max(500)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(write_review_form().product("LAMP").max(500)))
}

#[test]
fn write_review_form_overrides_copy() {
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
