import { mount, signal, View } from "nsh";
import { Knob } from "ely-nsh";

function Knobs() {
  const gain = signal(42);
  const stepped = signal(50);
  const cutoff = signal(64);
  return (
    <View class="flex-row flex-wrap items-end justify-center gap-6">
      <Knob label="GAIN" value={gain()} onChange={({ value }) => gain.set(value)} />
      <Knob label="STEP" value={stepped()} step={10} onChange={({ value }) => stepped.set(value)} />
      <Knob label="CUTOFF" size="large" max={127} value={cutoff()} onChange={({ value }) => cutoff.set(value)} />
    </View>
  );
}

function App() {
  return (
    <View testID="gate" class="flex-1 bg-background items-center justify-center p-9">
      <Knobs />
    </View>
  );
}

mount(App);
