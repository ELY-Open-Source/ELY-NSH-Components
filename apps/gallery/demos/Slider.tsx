import { signal, View } from "nsh";
import { Slider } from "ely-nsh";

export default function SliderDemo() {
  const v = signal<number | [number, number]>(72);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Slider label="Volume" value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
