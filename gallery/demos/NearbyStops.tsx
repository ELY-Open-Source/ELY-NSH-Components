import { View } from "nsh";
import { NearbyStops } from "ely/travel";
import { sample } from "../samples/travel";

/** 1762 NearbyStops: stops near the user: keys to show bus, tram or rail, and the stops with their distance and lines. */
export function Demo() {
  return (
    <View class="gap-6">
      <NearbyStops stops={sample.nearby_stops} details={sample.nearby_details} />
      <NearbyStops stops={sample.nearby_stops} details={sample.nearby_details} mode={1} variant="index" />
    </View>
  );
}
