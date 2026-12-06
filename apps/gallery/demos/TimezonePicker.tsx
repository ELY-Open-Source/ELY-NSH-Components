import { signal, View } from "nsh";
import { TimezonePicker } from "ely-nsh";

export default function TimezonePickerDemo() {
  const zone = signal<any>("Europe/Berlin");
  return (
    <View class="w-full max-w-[720px] gap-9">
      <TimezonePicker label="Session timezone" value={zone()} onChange={({ value }) => zone.set(value)} />
    </View>
  );
}
