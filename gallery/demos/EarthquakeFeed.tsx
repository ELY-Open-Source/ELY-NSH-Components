import { View } from "nsh";
import { EarthquakeFeed } from "ely/gov";
import { sample } from "../samples/gov";

/** 2459 EarthquakeFeed: earthquake alerts: the latest quake as a notice with its magnitude and place, and all recent quakes with depth and time in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <EarthquakeFeed places={sample.quake_places} magnitudes={[4.6, 2.9, 3.4, 2.1]} depths={[10, 8, 22, 5]} times={sample.quake_times} />
      <EarthquakeFeed places={sample.quake_places} magnitudes={[4.6, 2.9, 3.4, 2.1]} depths={[10, 8, 22, 5]} times={sample.quake_times} variant="row" />
    </View>
  );
}
