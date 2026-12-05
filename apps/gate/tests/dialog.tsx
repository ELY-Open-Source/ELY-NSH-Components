import { mount, signal, Text, View } from "nsh";
import { Dialog, Knob } from "ely-nsh";

function Fixture() {
  const open = signal(true);
  const value = signal(10);
  return (
    <View class="flex-1">
      <Text testID="state">{open() ? "open" : "closed"}</Text>
      <Dialog open={open()} title="D" onClose={() => open.set(false)}>
        <Knob label="K" value={value()} onChange={({ value: next }) => value.set(next)} />
        <Text testID="value">{`v=${value()}`}</Text>
      </Dialog>
    </View>
  );
}

mount(Fixture);
