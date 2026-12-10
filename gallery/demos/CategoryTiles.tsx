import { View } from "nsh";
import { CategoryTiles } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0615 CategoryTiles: the departments as a grid of captioned photo tiles under a heading; a tile opens its department. */
export function Demo() {
  return (
    <View class="gap-6">
      <CategoryTiles images={sample.photos} names={sample.departments} />
      <CategoryTiles images={sample.photos} names={sample.departments} variant="strip" />
    </View>
  );
}
