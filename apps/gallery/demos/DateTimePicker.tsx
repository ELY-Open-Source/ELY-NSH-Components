import { signal, View } from "nsh";
import { DateTimePicker } from "ely-nsh";

export default function DateTimePickerDemo() {
  const stamp = signal<any>("2026-12-05T10:00");
  return (
    <View class="w-full max-w-[720px] gap-9">
      <DateTimePicker label="Session start" value={stamp()} onChange={({ value }) => stamp.set(value)} />
    </View>
  );
}
