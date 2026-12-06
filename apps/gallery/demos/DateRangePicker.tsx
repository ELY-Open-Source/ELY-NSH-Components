import { signal, View } from "nsh";
import { DateRangePicker } from "ely-nsh";

export default function DateRangePickerDemo() {
  const span = signal<any>(null);
  return (
    <View class="w-full max-w-[720px] gap-9">
      <DateRangePicker label="Studio booking" value={span()} onChange={({ value }) => span.set(value)} />
    </View>
  );
}
