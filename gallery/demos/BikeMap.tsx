import { View } from "nsh";
import { BikeMap } from "ely/travel";
import { sample } from "../samples/travel";

/** 1767 BikeMap: bikes and docks around the user: views for bikes, e-bikes and docks with their counts, the points plotted, and a legend to hide a kind. */
export function Demo() {
  return (
    <View class="gap-6">
      <BikeMap points={sample.bike_points} counts={sample.bike_counts} />
      <BikeMap points={sample.bike_points} counts={sample.bike_counts} mode={1} variant="sized" />
    </View>
  );
}
