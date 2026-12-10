import { View } from "nsh";
import { SignalStrength } from "ely/home";

/** 1602 SignalStrength: how well a device hears the hub: bars, the level in dBm, and a word for it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SignalStrength bars={4} dbm="-52" />
      <SignalStrength bars={1} dbm="-88" variant="ink" />
    </View>
  );
}
