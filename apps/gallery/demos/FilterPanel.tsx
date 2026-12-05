import { signal, View } from "nsh";
import { FilterPanel } from "ely-nsh";

export default function FilterPanelDemo() {
  const v = signal(["Bass", "WAV"]);
  return (
    <View class="w-full max-w-[480px]">
      <FilterPanel
        label="Filters"
        groups={["Instrument", "Format"]}
        sizes={[3, 3]}
        options={["Drums", "Bass", "Vocals", "WAV", "FLAC", "MP3"]}
        value={v()}
        onApply={({ value }) => v.set(value)}
      />
    </View>
  );
}
