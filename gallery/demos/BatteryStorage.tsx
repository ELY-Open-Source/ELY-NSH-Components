import { View } from "nsh";
import { BatteryStorage } from "ely/home";

/** 1562 BatteryStorage: the home battery: its charge, the power in or out now, and the mode it runs in. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatteryStorage charge={0.72} charging power={1.5} mode={0} />
      <BatteryStorage charge={0.18} power={-2.1} mode={2} variant="bar" />
    </View>
  );
}
