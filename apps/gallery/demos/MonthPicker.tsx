import { signal, View } from "nsh";
import { MonthPicker } from "ely-nsh";

export default function MonthPickerDemo() {
  const month = signal<any>("2026-12");
  return (
    <View class="w-full max-w-[720px] gap-9">
      <MonthPicker label="Release month" value={month()} onChange={({ value }) => month.set(value)} />
    </View>
  );
}
