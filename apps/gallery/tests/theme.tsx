import { colorScheme, mount, signal, Text, token, View } from "nsh";
import { Fader, Themes } from "ely-nsh";

let built = 0;

function Fixture() {
  built += 1;
  const value = signal(40);
  const current = signal("");
  const refused = signal(0);
  const read = () => Themes.current().then((id) => current.set(id));
  const choose = (id: string) =>
    Themes.set(id).then(read, () => {
      refused.set(refused() + 1);
      return read();
    });
  read();
  return (
    <View class="flex-1 items-center justify-center gap-6 bg-background">
      <Fader label="F" value={value()} onChange={({ value: next }) => value.set(next)} />
      <Text testID="value">{`v=${value()}`}</Text>
      <Text testID="built">{`b=${built}`}</Text>
      <Text testID="accent">{`a=${token("primary")}`}</Text>
      <Text testID="scheme">{`s=${colorScheme()}`}</Text>
      <Text testID="current">{`c=${current()}`}</Text>
      <Text testID="refused">{`r=${refused()}`}</Text>
      <View role="button" accessibilityLabel="MOSS" class="size-11" onPress={() => choose("moss")} />
      <View role="button" accessibilityLabel="GRAPHITE" class="size-11" onPress={() => choose("graphite")} />
      <View role="button" accessibilityLabel="NEON" class="size-11" onPress={() => choose("neon")} />
    </View>
  );
}

mount(Fixture);
