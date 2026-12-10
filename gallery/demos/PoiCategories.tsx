import { View } from "nsh";
import { PoiCategories } from "ely/car";
import { sample } from "../samples/car";

/** 1644 PoiCategories: what is nearby by kind, a card for each with how many there are. */
export function Demo() {
  return (
    <View class="gap-6">
      <PoiCategories counts={sample.poi_counts} />
      <PoiCategories counts={sample.poi_counts} variant="masonry" />
    </View>
  );
}
