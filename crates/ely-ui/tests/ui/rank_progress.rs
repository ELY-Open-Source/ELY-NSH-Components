//! 2143 RankProgress: generated from compose; renders and answers its checks.

use ely_nsh_game::{rank_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rank_progress().points(60.0).change(18.0).next("Gold II").results(vec![1, 0]))))
}

#[test]
fn rank_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Gold II/").unwrap(), "missing {}; on screen: {:?}", "label:/Gold II/", app.screen().texts());
    assert!(app.screen().matches("text:WIN").unwrap(), "missing {}; on screen: {:?}", "text:WIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RP_CHANGE".into(), "QV0S0".into()), ("RP_LOSS".into(), "QV1S0".into()), ("RP_POINTS".into(), "QV2S0 {value}".into()), ("RP_RECENT".into(), "QV3S0".into()), ("RP_TO".into(), "QV4S0 {rank}".into()), ("RP_WIN".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rank_progress().points(60.0).change(18.0).next("Gold II").results(vec![1, 0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rank_progress().points(60.0).change(18.0).next("Gold II").results(vec![1, 0]))))
}

#[test]
fn rank_progress_overrides_copy() {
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
