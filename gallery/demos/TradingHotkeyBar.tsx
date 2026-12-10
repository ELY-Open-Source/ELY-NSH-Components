import { signal, Text, View } from "nsh";
import { TradingHotkeyBar } from "ely/finance";
import { copy, fill } from "../copy";

/** 0395 TradingHotkeyBar: four actions on F1–F4 and the last one fired. */
export function Demo() {
  const last = signal("");
  const actions = [
    { id: copy.hotkey.buy, label: copy.hotkey.buy, key: "f1", variant: "accent" as const },
    { id: copy.hotkey.sell, label: copy.hotkey.sell, key: "f2", variant: "primary" as const },
    { id: copy.hotkey.cancel, label: copy.hotkey.cancel, key: "f3", variant: "outline" as const },
    { id: copy.hotkey.flatten, label: copy.hotkey.flatten, key: "f4", variant: "quiet" as const },
  ];
  return (
    <View class="gap-4">
      <TradingHotkeyBar actions={actions} onAction={({ id }) => last.set(id)} />
      <Text class="font-mono text-xs text-foreground">{fill(copy.hotkey.last, { action: last() })}</Text>
    </View>
  );
}
