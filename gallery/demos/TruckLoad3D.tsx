import { View } from "nsh";
import { TruckLoad3D } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0762 TruckLoad3D: the pallets in a trailer seen from above or the side, each a dot at its place, the view turned on a segment, and the floor used on a lamp bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <TruckLoad3D pallets={sample.pallets} used={0.68} />
      <TruckLoad3D pallets={sample.pallets} used={0.68} variant="bubble" />
    </View>
  );
}
