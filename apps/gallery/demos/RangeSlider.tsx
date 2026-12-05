import { signal, View } from "nsh";
import { RangeSlider } from "ely-nsh";

export default function RangeSliderDemo() {
  const v = signal<number | [number, number]>([16, 48]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <RangeSlider label="Loop range" value={v()} min={0} max={64} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
