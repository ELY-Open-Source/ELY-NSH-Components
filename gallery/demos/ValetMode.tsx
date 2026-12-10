import { View } from "nsh";
import { ValetMode } from "ely/car";

/** 1687 ValetMode: valet mode: what it limits, a four-digit PIN to turn it on or off, and whether it is on. */
export function Demo() {
  return (
    <View class="gap-6">
      <ValetMode checked />
      <ValetMode invalid variant="warning" />
    </View>
  );
}
