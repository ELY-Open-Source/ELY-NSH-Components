//! 1966 LiveBlog: generated from compose; renders and answers its checks.

use ely_nsh_media::{live_blog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_blog().updates(vec!["Rain".into()]).times(vec!["10:02".into()]).waiting(3).on_reveal(move || said.set("reveal".into())))))
}

#[test]
fn live_blog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/3/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reveal").unwrap(), "missing {}; on screen: {:?}", "text:said:reveal", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_COUNT".into(), "QV0S0 {n}".into()), ("LB_LABEL".into(), "QV1S0".into()), ("LB_LATEST".into(), "QV2S0".into()), ("LB_LIVE".into(), "QV3S0".into()), ("LB_NEW".into(), "QV4S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_blog().updates(vec!["Rain".into()]).times(vec!["10:02".into()]).waiting(3).on_reveal(move || said.set("reveal".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_blog().updates(vec!["Rain".into()]).times(vec!["10:02".into()]).waiting(3).on_reveal(move || said.set("reveal".into())))))
}

#[test]
fn live_blog_overrides_copy() {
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
