//! 1473 TaskFromComment: generated from compose; renders and answers its checks.

use ely_nsh_video::{task_from_comment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_from_comment().author("Ana").comment("Swap the music at 1:12.").people(vec!["Leo".into()]).due("2026-12-14").on_create(move || said.set("create".into())))))
}

#[test]
fn task_from_comment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/swap the music/i").unwrap(), "missing {}; on screen: {:?}", "text:/swap the music/i", app.screen().texts());
    app.press("text:CREATE TASK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create").unwrap(), "missing {}; on screen: {:?}", "text:said:create", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_ASSIGN".into(), "QV0S0".into()), ("TF_CHECKED".into(), "QV1S0 {item}".into()), ("TF_CREATE".into(), "QV2S0".into()), ("TF_DUE".into(), "QV3S0".into()), ("TF_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("TF_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("TF_PICK".into(), "QV6S0".into()), ("TF_WEEKDAYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_from_comment().author("Ana").comment("Swap the music at 1:12.").people(vec!["Leo".into()]).due("2026-12-14").on_create(move || said.set("create".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_from_comment().author("Ana").comment("Swap the music at 1:12.").people(vec!["Leo".into()]).due("2026-12-14").on_create(move || said.set("create".into())))))
}

#[test]
fn task_from_comment_overrides_copy() {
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
