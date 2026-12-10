import { View } from "nsh";
import { MapCanvas } from "ely/travel";
import { sample } from "../samples/travel";

/** 1805 MapCanvas: the map itself: a tile held at its ratio under crop marks, the centre's coordinates, and a stepper for the zoom level. */
export function Demo() {
  return (
    <View class="gap-6">
      <MapCanvas src={sample.map_tile} coords={sample.map_coords} zoom={13} />
      <MapCanvas src={sample.map_tile} coords={sample.map_coords} zoom={9} variant="plain" />
    </View>
  );
}
