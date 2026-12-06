import { signal, View } from "nsh";
import { Button, Drawer, Knob } from "ely-nsh";

export default function DrawerDemo() {
  const open = signal(false);
  const gain = signal(64);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Settings" onPress={() => open.set(true)} />
      <Drawer open={open()} title="Track settings" onClose={() => open.set(false)}>
        <View class="items-center">
          <Knob label="Gain" value={gain()} onChange={({ value }) => gain.set(value)} />
        </View>
      </Drawer>
    </View>
  );
}
