import { mount, signal, Text, View } from "nsh";
import { Fader } from "ely-nsh";

function Fixture() {
  const value = signal(40);
  return (
    <View class="flex-1 items-center justify-center">
      <Fader label="F" value={value()} onChange={({ value: next }) => value.set(next)} />
      <Text testID="value">{String(value())}</Text>
    </View>
  );
}

mount(Fixture);
