import { View } from "nsh";
import { CategoryNav } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0614 CategoryNav: the category tree walked down a level at a time: the path so far as breadcrumbs, the level's categories as a list, a leaf opening its aisle. */
export function Demo() {
  return (
    <View class="gap-6">
      <CategoryNav names={sample.categories} parents={sample.category_parents} />
      <CategoryNav names={sample.categories} parents={sample.category_parents} variant="arrow" />
    </View>
  );
}
