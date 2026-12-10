import { View } from "nsh";
import { RentalTimer } from "ely/travel";

/** 1770 RentalTimer: how long the ride has run, in minutes and seconds on a segment readout, a lamp for riding or paused, a pause key and a key held to end. */
export function Demo() {
  return (
    <View class="gap-6">
      <RentalTimer elapsed={754} running />
      <RentalTimer elapsed={1830} variant="lcd" />
    </View>
  );
}
