import { signal, View } from "nsh";
import { InputAffix } from "ely-nsh";

export default function InputAffixes() {
  const tempo = signal("");
  const price = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <InputAffix label="Tempo" suffix="BPM" value={tempo()} onChange={({ value }) => tempo.set(value)} />
      <InputAffix label="Price" prefix="$" value={price()} onChange={({ value }) => price.set(value)} />
    </View>
  );
}
