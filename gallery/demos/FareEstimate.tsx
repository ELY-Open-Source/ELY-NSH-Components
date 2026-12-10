import { View } from "nsh";
import { FareEstimate } from "ely/travel";
import { sample } from "../samples/travel";

/** 1732 FareEstimate: what the ride should cost: the low and high fare on a segment readout, the parts of the fare, and a note that it may change. */
export function Demo() {
  return (
    <View class="gap-6">
      <FareEstimate low={12.4} high={17.9} parts={sample.fare_parts} amounts={sample.fare_amounts} />
      <FareEstimate low={21} high={26.5} parts={sample.fare_parts} amounts={sample.fare_amounts} variant="lcd" />
    </View>
  );
}
