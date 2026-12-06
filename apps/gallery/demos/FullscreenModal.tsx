import { signal, View } from "nsh";
import { Button, FullscreenModal, Knob } from "ely-nsh";

export default function FullscreenModalDemo() {
  const open = signal(false);
  const gain = signal(64);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Open mixer" onPress={() => open.set(true)} />
      <FullscreenModal open={open()} title="Mixer" onClose={() => open.set(false)}>
        <View class="items-center">
          <Knob label="Pan" value={gain()} onChange={({ value }) => gain.set(value)} />
        </View>
      </FullscreenModal>
    </View>
  );
}
