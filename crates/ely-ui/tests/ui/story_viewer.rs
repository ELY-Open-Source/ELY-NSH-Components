//! 1873 StoryViewer: generated from compose; renders and answers its checks.

use ely_nsh_social::{story_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(story_viewer().open(true).author("Mara").images(vec!["a.png".into(), "b.png".into()]).on_seen(move |i: &u32| said.set(format!("seen {i}").into())))))
}

#[test]
fn story_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Next story").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seen 1").unwrap(), "missing {}; on screen: {:?}", "text:said:seen 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_BACK".into(), "QV0S0".into()), ("SV_CLOSE".into(), "QV1S0".into()), ("SV_MISSING".into(), "QV2S0".into()), ("SV_NEXT".into(), "QV3S0".into()), ("SV_PROGRESS".into(), "QV4S0".into()), ("SV_READ".into(), "QV5S0 {value}".into()), ("SV_REPLY".into(), "QV6S0".into()), ("SV_REPLY_HINT".into(), "QV7S0".into()), ("SV_WORDS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 {n} {max} | QV8S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(story_viewer().open(true).author("Mara").images(vec!["a.png".into(), "b.png".into()]).on_seen(move |i: &u32| said.set(format!("seen {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(story_viewer().open(true).author("Mara").images(vec!["a.png".into(), "b.png".into()]).on_seen(move |i: &u32| said.set(format!("seen {i}").into())))))
}

#[test]
fn story_viewer_overrides_copy() {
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
