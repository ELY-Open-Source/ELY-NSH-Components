import { View } from "nsh";
import { SoilingLoss } from "ely/energy";
import { sample } from "../samples/energy";

/** 2323 SoilingLoss: dirt on the panels: the energy lost to soiling this month, the soiling ratio since the last clean, and a key to book a clean. */
export function Demo() {
  return (
    <View class="gap-6">
      <SoilingLoss lost="38.2 MWh" delta="+11%" days={sample.days} ratio={[99.6, 99.1, 98.4, 97.8, 97.0, 96.1]} />
      <SoilingLoss lost="12.5 MWh" delta="-6%" days={sample.days} ratio={[99.9, 99.7, 99.5, 99.2, 98.9, 98.7]} variant="ink" />
    </View>
  );
}
