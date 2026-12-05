import { signal, View } from "nsh";
import { Stepper } from "ely-nsh";

export default function StepperDemo() {
  const v = signal<number | null>(2);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Stepper label="Channels" value={v()} min={1} max={8} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
