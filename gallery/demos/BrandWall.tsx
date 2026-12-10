import { View } from "nsh";
import { BrandWall } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0616 BrandWall: the brands as a wall of stamped marks narrowed by a search; a brand's key opens its shop. */
export function Demo() {
  return (
    <View class="gap-6">
      <BrandWall brands={sample.brands} />
      <BrandWall brands={sample.brands} variant="mark" size="large" />
    </View>
  );
}
