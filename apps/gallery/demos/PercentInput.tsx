import { signal, View } from "nsh";
import { PercentInput } from "ely-nsh";

export default function PercentInputDemo() {
  const v = signal<number | null>(35);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PercentInput label="Mix" value={v()} min={0} max={100} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
