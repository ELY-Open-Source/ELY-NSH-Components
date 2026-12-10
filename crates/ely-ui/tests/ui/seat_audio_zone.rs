//! 1659 SeatAudioZone: generated from compose; renders and answers its checks.

use ely_car::{seat_audio_zone};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seat_audio_zone().seats(vec![0]).volume(0.5).on_seat(move |e: &ely_car::SeatAudioZoneEvent| { if let ely_car::SeatAudioZoneEvent::Seat(i, on) = e { said.set(format!("seat {i} {on}").into()) } }))))
}

#[test]
fn seat_audio_zone_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REAR LEFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seat 2 true").unwrap(), "missing {}; on screen: {:?}", "text:said:seat 2 true", app.screen().texts());
}
