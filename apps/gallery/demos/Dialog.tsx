import { signal, Text, View } from "nsh";
import { Dialog, Knob } from "ely-nsh";

export default function Envelope() {
  const open = signal(false);
  const attack = signal(12);
  const release = signal(48);
  return (
    <View class="items-center">
      <View
        role="button"
        class="h-11 px-6 items-center justify-center rounded-sm border border-border active:bg-muted"
        onPress={() => open.set(true)}
      >
        <Text class="text-[10px] uppercase tracking-widest font-medium text-foreground">ENVELOPE</Text>
      </View>
      <Dialog open={open()} title="Envelope" onClose={() => open.set(false)}>
        <View class="flex-row justify-center gap-6">
          <Knob label="ATTACK" value={attack()} onChange={({ value }) => attack.set(value)} />
          <Knob label="RELEASE" value={release()} onChange={({ value }) => release.set(value)} />
        </View>
      </Dialog>
    </View>
  );
}
