import { View } from "nsh";
import { ArpPattern } from "ely/audio";
import { sample } from "../samples/audio";

/** 1325 ArpPattern: an arpeggiator: mode, rate, octaves, gate and latch on its panel, and a keyboard to hold the notes it plays. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArpPattern modes={sample.arp_modes} rates={sample.arp_rates} values={[2, 1, 2, 0.6]} />
      <ArpPattern modes={sample.arp_modes} rates={sample.arp_rates} values={[0, 2, 1, 0.3]} variant="ink" />
    </View>
  );
}
