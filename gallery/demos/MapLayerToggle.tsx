import { View } from "nsh";
import { MapLayerToggle } from "ely/car";
import { sample } from "../samples/car";

/** 1650 MapLayerToggle: which layers show on the map, a chip for each that latches. */
export function Demo() {
  return (
    <View class="gap-6">
      <MapLayerToggle value={sample.map_layers} />
      <MapLayerToggle value={[]} variant="accent" />
    </View>
  );
}
