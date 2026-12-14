//! 1886 PhotoGrid: generated from compose; renders and answers its checks.

use ely_nsh_social::{photo_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_grid().images(vec!["a.png".into()]).captions(vec!["One".into()]).total(30).on_more(move || said.set("more".into())))))
}

#[test]
fn photo_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD MORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PG_COUNT".into(), "QV0S0 {n}".into()), ("PG_LABEL".into(), "QV1S0".into()), ("PG_MORE".into(), "QV2S0".into()), ("PG_SHOWN".into(), "QV3S0 {n}".into()), ("PG_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_grid().images(vec!["a.png".into()]).captions(vec!["One".into()]).total(30).on_more(move || said.set("more".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_grid().images(vec!["a.png".into()]).captions(vec!["One".into()]).total(30).on_more(move || said.set("more".into())))))
}

#[test]
fn photo_grid_overrides_copy() {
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
