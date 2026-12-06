import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  AgendaView, Calendar, Countdown, DatePicker, DateRangePicker, DateTimePicker, DayView, MonthPicker, TimePicker, TimezonePicker, WeekView,
  YearPicker,
} from "ely-nsh";

// Test-only probes: each date control writes what it holds as `<name>=<json>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Swap(props: { onEnd: () => void }) {
  const a = Date.now() - 1000;
  const until = signal(a);
  setTimeout(() => until.set(a - 1000), 300);
  setTimeout(() => until.set(a), 600);
  return <Countdown label="Swap" until={until()} onEnd={props.onEnd} />;
}

function Fixture() {
  const one = <T,>(name: string, start: T) => {
    const v = signal<T>(start);
    return { v, read: () => `${name}=${JSON.stringify(v())}`, set: ({ value }: { value: T }) => v.set(value) };
  };
  const day = one<any>("day", "2026-12-05"), date = one<any>("date", null), span = one<any>("span", null);
  const stamp = one<any>("stamp", "2026-12-05T09:30"), time = one<any>("time", "09:30");
  const month = one<any>("month", "2026-12"), year = one<any>("year", "2026"), zone = one<any>("zone", "Europe/Berlin");
  const blank = one<any>("blank", null);
  const pressed = one<any>("pressed", ""), ended = one<any>("ended", 0);
  const EVENTS = [
    { id: "mix", title: "Mix", start: "2026-12-07T09:00", end: "2026-12-07T11:00" },
    { id: "call", title: "Call", start: "2026-12-07T09:30", end: "2026-12-07T10:00" },
    { id: "master", title: "Master", start: "2026-12-08T14:00", end: "2026-12-08T15:30" },
    { id: "broken", title: "Broken", start: "2026-12-08T16:00", end: "2026-12-08T15:00" },
  ];
  const press = ({ value }: { value: string }) => pressed.v.set(value);
  const many = Array.from({ length: 100000 }, (_, i) => ({ id: `e${i}`, title: `E${i}`, start: "2026-12-09T09:00", end: "2026-12-09T10:00" }));
  return (
    <View class="flex-1 gap-2 p-6">
      {[
        ["Calendar", () => <Calendar label="Session" value={day.v()} min="2026-12-02" onChange={day.set} />],
        ["DatePicker", () => <DatePicker label="Date" value={date.v()} onChange={date.set} />],
        ["DateRangePicker", () => <DateRangePicker label="Tour" value={span.v()} onChange={span.set} />],
        ["DateTimePicker", () => <DateTimePicker label="Release" value={stamp.v()} onChange={stamp.set} />],
        ["TimePicker", () => <TimePicker label="Doors" value={time.v()} onChange={time.set} />],
        ["MonthPicker", () => <MonthPicker label="Billing" value={month.v()} onChange={month.set} />],
        ["YearPicker", () => <YearPicker label="Archive" value={year.v()} onChange={year.set} />],
        ["WeekView", () => <WeekView label="Week" events={EVENTS} start="2026-12-07" onPress={press} />],
        ["DayView", () => <DayView label="Day" events={EVENTS} start="2026-12-07" onPress={press} />],
        ["AgendaView", () => <AgendaView label="Agenda" events={EVENTS} onPress={press} />],
        ["AgendaEmpty", () => <AgendaView label="Agenda" events={[]} />],
        ["TimezonePicker", () => <TimezonePicker label="Zone" value={zone.v()} onChange={zone.set} />],
        ["AgendaLarge", () => <AgendaView label="Agenda" events={many} onPress={press} />],
        ["WeekSeconds", () => <WeekView label="Week" events={[{ id: "tick", title: "Tick", start: "2026-12-07T08:00:10", end: "2026-12-07T08:00:50" }]} start="2026-12-07" onPress={press} />],
        ["DateTimeEmpty", () => <DateTimePicker label="Release" value={blank.v()} onChange={blank.set} />],
        ["CountdownSwap", () => <Swap onEnd={() => ended.v.set(ended.v() + 1)} />],
        ["Countdown", () => <Countdown label="Launch" until={Date.now() + 2500} onEnd={() => ended.v.set(ended.v() + 1)} />],
      ]
        .filter(([n]) => only === null || only === n)
        .map(([, make]) => (make as () => JSX.Element)())}
      {[blank, day, date, span, stamp, time, month, year, zone, pressed, ended].map((p) => <Text>{p.read()}</Text>)}
    </View>
  );
}

mount(Fixture);
