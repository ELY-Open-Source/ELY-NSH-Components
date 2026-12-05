import { mount, reduceMotion, signal, Text, View } from "nsh";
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

// The bench reads whether reduced motion would land its animations at once.
console.log(`@@bench motion ${reduceMotion() ? "reduced" : "full"}`);

mount(Fixture);
