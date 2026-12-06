import { signal, View } from "nsh";
import { Button, Sheet, Knob } from "ely-nsh";

export default function SheetDemo() {
  const open = signal(false);
  const gain = signal(64);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Export" onPress={() => open.set(true)} />
      <Sheet open={open()} title="Export" onClose={() => open.set(false)}>
        <View class="items-center">
          <Knob label="Level" value={gain()} onChange={({ value }) => gain.set(value)} />
        </View>
      </Sheet>
    </View>
  );
}
