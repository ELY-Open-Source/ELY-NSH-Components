import { signal, View } from "nsh";
import { Calendar } from "ely-nsh";

export default function CalendarDemo() {
  const day = signal<any>("2026-12-05");
  return (
    <View class="w-full max-w-[720px] gap-9">
      <Calendar label="Session calendar" value={day()} onChange={({ value }) => day.set(value)} />
    </View>
  );
}
