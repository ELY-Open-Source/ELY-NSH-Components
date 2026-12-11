import { View } from "nsh";
import { CityModel3D } from "ely/gov";
import { sample } from "../samples/gov";

/** 2447 CityModel3D: the 3D city model: the camera view to show, the rendered view, a dial for the heading, and the layers drawn. */
export function Demo() {
  return (
    <View class="gap-6">
      <CityModel3D renders={sample.city_renders} layers={sample.model_layers} heading={45} />
      <CityModel3D renders={sample.city_renders} layers={sample.model_layers} heading={210} variant="plate" />
    </View>
  );
}
