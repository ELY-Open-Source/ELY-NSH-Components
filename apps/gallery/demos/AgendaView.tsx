import { View } from "nsh";
import { AgendaView } from "ely-nsh";

const EVENTS = [
  { id: "e0", title: "Night drive mix", start: "2026-12-07T09:00", end: "2026-12-07T11:00" },
  { id: "e1", title: "Vocal comping", start: "2026-12-07T13:00", end: "2026-12-07T15:30" },
  { id: "e2", title: "Stem export", start: "2026-12-08T10:00", end: "2026-12-08T12:00" },
  { id: "e3", title: "Client review", start: "2026-12-09T14:00", end: "2026-12-09T16:00" },
  { id: "e4", title: "Master delivery", start: "2026-12-10T11:00", end: "2026-12-10T13:00" },
];

export default function AgendaViewDemo() {
  return (
    <View class="w-full max-w-[960px]" style={{ height: 560 }}>
      <AgendaView label="Upcoming sessions" events={EVENTS} />
    </View>
  );
}
