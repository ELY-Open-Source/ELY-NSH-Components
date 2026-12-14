//! 0830 EducationArticleCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{education_article_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(education_article_card().title("Sleep and blood pressure").summary("Why rest matters.").minutes(4).topic("Heart").on_read(move || said.set("read".into()))))
}

#[test]
fn education_article_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Why rest matters.").unwrap(), "missing {}; on screen: {:?}", "text:Why rest matters.", app.screen().texts());
    app.press("text:READ ARTICLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:read").unwrap(), "missing {}; on screen: {:?}", "text:said:read", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EA_META".into(), "QV0S0 {topic} {n}".into()), ("EA_NO_IMAGE".into(), "QV1S0".into()), ("EA_READ".into(), "QV2S0".into()), ("EA_SAVE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(education_article_card().title("Sleep and blood pressure").summary("Why rest matters.").minutes(4).topic("Heart").on_read(move || said.set("read".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(education_article_card().title("Sleep and blood pressure").summary("Why rest matters.").minutes(4).topic("Heart").on_read(move || said.set("read".into()))))
}

#[test]
fn education_article_card_overrides_copy() {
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
