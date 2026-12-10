import { View } from "nsh";
import { LayerPicker } from "ely/travel";
import { sample } from "../samples/travel";

/** 1822 LayerPicker: how the map looks: the base map as segments, and the layers over it as boxes with a line on each. */
export function Demo() {
  return (
    <View class="gap-6">
      <LayerPicker layers={sample.layers_on} />
      <LayerPicker base={1} layers={sample.layers_on} variant="cards" />
    </View>
  );
}
