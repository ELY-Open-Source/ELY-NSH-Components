import { View } from "nsh";
import { DetentionTimer } from "ely/logistics";

/** 0774 DetentionTimer: a truck kept waiting: time on site on a lit readout, free time used up on a bar, the lamp lit once charges run, the charge so far, and a key to bill it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DetentionTimer minutes={95} free={120} rate={65} currency="EUR" />
      <DetentionTimer minutes={204} free={120} rate={65} currency="EUR" variant="lcd" />
    </View>
  );
}
