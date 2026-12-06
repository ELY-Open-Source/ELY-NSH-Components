import { signal, View } from "nsh";
import { TimePicker } from "ely-nsh";

export default function TimePickerDemo() {
  const time = signal<any>("10:00");
  return (
    <View class="w-full max-w-[720px] gap-9">
      <TimePicker label="Start time" value={time()} onChange={({ value }) => time.set(value)} />
    </View>
  );
}
