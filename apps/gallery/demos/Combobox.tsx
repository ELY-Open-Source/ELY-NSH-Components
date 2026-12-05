import { signal, View } from "nsh";
import { Combobox } from "ely-nsh";

export default function ComboboxDemo() {
  const v = signal<string[]>([]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Combobox label="Instrument" placeholder="Find instrument" options={["Kick", "Snare", "Hi-hat", "Bass", "Synth lead", "Pad", "Piano", "Strings"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
