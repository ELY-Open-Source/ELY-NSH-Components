import { View } from "nsh";
import { MapView } from "ely/car";
import { sample } from "../samples/car";

/** 1634 MapView: the map around the car as a grid of tiles shaded by traffic, keys to zoom out and in, and north up or heading up. */
export function Demo() {
  return (
    <View class="gap-6">
      <MapView rows={sample.map_rows} columns={sample.map_columns} traffic={sample.map_traffic} orient={0} />
      <MapView rows={sample.map_rows} columns={sample.map_columns} traffic={sample.map_traffic} orient={1} variant="dots" />
    </View>
  );
}
