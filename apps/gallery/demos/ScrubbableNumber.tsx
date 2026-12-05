import { signal, View } from "nsh";
import { ScrubbableNumber } from "ely-nsh";

export default function ScrubbableNumberDemo() {
  const v = signal<number>(250);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ScrubbableNumber label="Release" unit="ms" value={v()} min={0} max={1000} step={50} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
