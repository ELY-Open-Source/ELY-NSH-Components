import { View } from "nsh";
import { HomeBatteryMode } from "ely/energy";

/** 2381 HomeBatteryMode: the home battery: its charge, the mode it runs in, and the charge it keeps back for outages. */
export function Demo() {
  return (
    <View class="gap-6">
      <HomeBatteryMode charge={0.7} charging={true} mode={0} reserve={20} />
      <HomeBatteryMode charge={0.94} mode={1} reserve={60} variant="list" />
    </View>
  );
}
