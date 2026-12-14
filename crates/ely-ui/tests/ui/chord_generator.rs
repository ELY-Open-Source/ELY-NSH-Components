//! 1326 ChordGenerator: generated from compose; renders and answers its checks.

use ely_nsh_audio::{chord_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chord_generator().keys(vec!["C major".into()]).chords(vec!["C".into(), "Am".into(), "F".into(), "G".into()]).notes(vec!["C E G".into(), "A C E".into(), "F A C".into(), "G B D".into()]).on_voicing(move |i: &u32| said.set(format!("voicing {i}").into())))))
}

#[test]
fn chord_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:voicing 1").unwrap(), "missing {}; on screen: {:?}", "text:said:voicing 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CH_CHECKED".into(), "QV0S0 {item}".into()), ("CH_KEY".into(), "QV1S0".into()), ("CH_NONE".into(), "QV2S0".into()), ("CH_PADS".into(), "QV3S0".into()), ("CH_PICK".into(), "QV4S0".into()), ("CH_VOICING".into(), "QV5S0".into()), ("CH_VOICINGS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("CH_WORDS".into(), "QV7S0 {key} | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chord_generator().keys(vec!["C major".into()]).chords(vec!["C".into(), "Am".into(), "F".into(), "G".into()]).notes(vec!["C E G".into(), "A C E".into(), "F A C".into(), "G B D".into()]).on_voicing(move |i: &u32| said.set(format!("voicing {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chord_generator().keys(vec!["C major".into()]).chords(vec!["C".into(), "Am".into(), "F".into(), "G".into()]).notes(vec!["C E G".into(), "A C E".into(), "F A C".into(), "G B D".into()]).on_voicing(move |i: &u32| said.set(format!("voicing {i}").into())))))
}

#[test]
fn chord_generator_overrides_copy() {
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
