import { View } from "nsh";
import { DayView } from "ely-nsh";

const EVENTS = [
  { id: "e0", title: "Soundcheck", start: "2026-12-07T09:00", end: "2026-12-07T10:00" },
  { id: "e1", title: "Lead take", start: "2026-12-07T10:30", end: "2026-12-07T12:30" },
  { id: "e2", title: "Bounce", start: "2026-12-07T15:00", end: "2026-12-07T16:00" },
];

export default function DayViewDemo() {
  return (
    <View class="w-full max-w-[960px]" style={{ height: 560 }}>
      <DayView label="Studio day" events={EVENTS} start="2026-12-07" />
    </View>
  );
}
