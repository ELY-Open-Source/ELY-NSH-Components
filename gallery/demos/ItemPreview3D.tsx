import { View } from "nsh";
import { ItemPreview3D } from "ely/game";
import { sample } from "../samples/game";

/** 2159 ItemPreview3D: an item seen from the front, side and top as drafted views, turned by a dial, zoomed by a slider, with a key to try it on. */
export function Demo() {
  return (
    <View class="gap-6">
      <ItemPreview3D views={sample.shots} name={sample.store_items[0]} turn={30} zoom={100} />
      <ItemPreview3D views={sample.shots} name={sample.store_items[1]} turn={180} zoom={150} variant="plate" />
    </View>
  );
}
