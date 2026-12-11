import { View } from "nsh";
import { OdMatrix } from "ely/gov";
import { sample } from "../samples/gov";

/** 2486 OdMatrix: origin and destination trips: trips between every pair of zones in a pivot, and the flows from each origin drawn as bands. */
export function Demo() {
  return (
    <View class="gap-6">
      <OdMatrix zones={sample.od_zones} trips={sample.od_trips} />
      <OdMatrix zones={sample.od_zones} trips={sample.od_trips} variant="plain" />
    </View>
  );
}
