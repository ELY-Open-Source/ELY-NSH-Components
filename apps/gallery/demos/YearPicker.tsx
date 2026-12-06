import { signal, View } from "nsh";
import { YearPicker } from "ely-nsh";

export default function YearPickerDemo() {
  const year = signal<any>("2026");
  return (
    <View class="w-full max-w-[720px] gap-9">
      <YearPicker label="Release year" value={year()} onChange={({ value }) => year.set(value)} />
    </View>
  );
}
