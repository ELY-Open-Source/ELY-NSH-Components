//! 1276 ClipBlock: generated from compose; renders and answers its checks.

use ely_nsh_audio::{clip_block};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(clip_block().name("Hook").start(5).length(4).levels(vec![0.2, 0.9, 0.4]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn clip_block_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPLIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_ACTIONS".into(), "QV0S0".into()), ("CB_BARS".into(), "QV1S0 {start} {end}".into()), ("CB_KEYS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("CB_LEVEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(clip_block().name("Hook").start(5).length(4).levels(vec![0.2, 0.9, 0.4]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(clip_block().name("Hook").start(5).length(4).levels(vec![0.2, 0.9, 0.4]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn clip_block_overrides_copy() {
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
