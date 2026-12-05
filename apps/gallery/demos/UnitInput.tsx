import { signal, View } from "nsh";
import { UnitInput } from "ely-nsh";

export default function UnitInputDemo() {
  const v = signal<number | null>(1200);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <UnitInput label="Cutoff" unit="Hz" step={10} value={v()} min={20} max={20000} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
