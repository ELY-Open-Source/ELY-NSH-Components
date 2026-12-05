import { signal, View } from "nsh";
import { FilterBar } from "ely-nsh";

export default function FilterBarDemo() {
  const v = signal(["Drums"]);
  return (
    <View class="w-full max-w-[560px]">
      <FilterBar label="Instrument filter" options={["All", "Drums", "Bass", "Vocals"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
