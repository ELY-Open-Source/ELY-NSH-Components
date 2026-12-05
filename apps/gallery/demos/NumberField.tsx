import { signal, View } from "nsh";
import { NumberField } from "ely-nsh";

export default function NumberFieldDemo() {
  const v = signal<number | null>(120);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <NumberField label="Tempo" value={v()} min={20} max={300} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
