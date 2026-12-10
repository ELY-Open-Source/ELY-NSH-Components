import { View } from "nsh";
import { PosTerminalScreen } from "ely/banking";

/** 0546 PosTerminalScreen: a card terminal face: an LCD of the amount and the prompt, four contactless lamps lit in turn, a keypad to key the sale. */
export function Demo() {
  return (
    <View class="gap-6">
      <PosTerminalScreen serial={204118} currency="USD" />
      <PosTerminalScreen serial={204118} currency="EUR" variant="ink" size="small" />
    </View>
  );
}
