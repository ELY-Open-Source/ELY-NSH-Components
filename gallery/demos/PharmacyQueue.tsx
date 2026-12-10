import { View } from "nsh";
import { PharmacyQueue } from "ely/medical";
import { sample } from "../samples/medical";

/** 0903 PharmacyQueue: prescriptions moving through a pharmacy: received, filling, checking and ready as columns, each moved along, with how many wait and the average wait on a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <PharmacyQueue orders={sample.rx_queue} lanes={[0, 0, 1, 2, 3, 1]} wait="14 MIN" />
      <PharmacyQueue orders={sample.rx_queue} lanes={[0, 0, 1, 2, 3, 1]} wait="14 MIN" variant="lanes" />
    </View>
  );
}
