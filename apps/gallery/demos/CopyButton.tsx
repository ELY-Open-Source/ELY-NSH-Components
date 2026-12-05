import { signal, Text, View } from "nsh";
import { CopyButton } from "ely-nsh";

export default function CopyButtons() {
  const copied = signal(0);
  return (
    <View class="flex-row items-center gap-4">
      <Text class="font-mono text-[13px] text-foreground tabular-nums">#1F6FEB</Text>
      <CopyButton value="#1F6FEB" label="Copy color" onCopy={() => copied.set(copied() + 1)} />
      <CopyButton value="#1F6FEB" label="Copy color" variant="outline" />
    </View>
  );
}
