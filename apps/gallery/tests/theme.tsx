import { colorScheme, mount, signal, Text, token, View } from "nsh";
import { Fader, Themes } from "ely-nsh";

let built = 0;

function Fixture() {
  built += 1;
  const value = signal(40);
  return (
    <View class="flex-1 items-center justify-center gap-6 bg-background">
      <Fader label="F" value={value()} onChange={({ value: next }) => value.set(next)} />
      <Text testID="value">{`v=${value()}`}</Text>
      <Text testID="built">{`b=${built}`}</Text>
      <Text testID="accent">{`a=${token("primary")}`}</Text>
      <Text testID="scheme">{`s=${colorScheme()}`}</Text>
      <View role="button" accessibilityLabel="MOSS" class="size-11" onPress={() => Themes.set("moss")} />
      <View role="button" accessibilityLabel="GRAPHITE" class="size-11" onPress={() => Themes.set("graphite")} />
    </View>
  );
}

mount(Fixture);
