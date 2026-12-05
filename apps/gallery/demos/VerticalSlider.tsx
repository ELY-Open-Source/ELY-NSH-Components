import { signal, View } from "nsh";
import { VerticalSlider } from "ely-nsh";

export default function VerticalSliderDemo() {
  const v = signal<number | [number, number]>(75);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <VerticalSlider label="Fader" value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
