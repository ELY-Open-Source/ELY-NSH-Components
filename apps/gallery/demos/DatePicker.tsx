import { signal, View } from "nsh";
import { DatePicker } from "ely-nsh";

export default function DatePickerDemo() {
  const date = signal<any>(null);
  return (
    <View class="w-full max-w-[720px] gap-9">
      <DatePicker label="Session date" value={date()} onChange={({ value }) => date.set(value)} />
    </View>
  );
}
