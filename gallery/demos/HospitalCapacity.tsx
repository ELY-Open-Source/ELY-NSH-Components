import { View } from "nsh";
import { HospitalCapacity } from "ely/gov";
import { sample } from "../samples/gov";

/** 2468 HospitalCapacity: hospital capacity: beds and intensive care in use at each hospital in bars, and each hospital's emergency wait. */
export function Demo() {
  return (
    <View class="gap-6">
      <HospitalCapacity hospitals={sample.hospitals} beds={[88, 72, 95, 64]} icu={[97, 80, 100, 55]} waits={sample.er_waits} />
      <HospitalCapacity hospitals={sample.hospitals} beds={[88, 72, 95, 64]} icu={[97, 80, 100, 55]} waits={sample.er_waits} variant="stacked" />
    </View>
  );
}
