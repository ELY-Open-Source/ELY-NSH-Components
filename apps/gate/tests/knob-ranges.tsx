import { mount, signal, Text, View } from "nsh";
import { Knob } from "ely-nsh";

function Fixture() {
  const tenths = signal(0);
  const short = signal(0);
  return (
    <View class="flex-1 items-center justify-center">
      <Knob label="T" max={1} step={0.1} value={tenths()} onChange={({ value }) => tenths.set(value)} />
      <Knob label="S" min={-60} max={6} step={5} value={short()} onChange={({ value }) => short.set(value)} />
      <Text testID="tenths">{`t=${tenths()}`}</Text>
      <Text testID="short">{`s=${short()}`}</Text>
    </View>
  );
}

mount(Fixture);
