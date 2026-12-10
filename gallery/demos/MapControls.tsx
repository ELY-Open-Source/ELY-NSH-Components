import { View } from "nsh";
import { MapControls } from "ely/travel";

/** 1806 MapControls: the map's tools on one bar: zoom in and out, north, layers and full screen in groups, over a row of lamps for the zoom level. */
export function Demo() {
  return (
    <View class="gap-6">
      <MapControls zoom={0.6} />
      <MapControls zoom={0.3} variant="keys" />
    </View>
  );
}
