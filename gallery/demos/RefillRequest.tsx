import { View } from "nsh";
import { RefillRequest } from "ely/medical";
import { sample } from "../samples/medical";

/** 0897 RefillRequest: asking for refills: the medicines ticked with refills left under each, the pharmacy picked, delivery or pickup switched, and a key to send once one is ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <RefillRequest medicines={sample.meds.slice(0, 3)} left={sample.refills_left} pharmacies={sample.pharmacies.slice(0, 3)} />
      <RefillRequest medicines={sample.meds.slice(0, 3)} left={sample.refills_left} pharmacies={sample.pharmacies.slice(0, 3)} variant="card" />
    </View>
  );
}
