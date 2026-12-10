import { View } from "nsh";
import { RecipeSelector } from "ely/industry";
import { sample } from "../samples/industry";

/** 2203 RecipeSelector: recipes to load: each recipe with its version, the chosen recipe's parameters, and a key to load it to the line. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecipeSelector recipes={sample.recipes} versions={sample.recipe_versions} terms={sample.recipe_terms} values={sample.recipe_values} />
      <RecipeSelector recipes={sample.recipes} versions={sample.recipe_versions} terms={sample.recipe_terms} values={sample.recipe_values} variant="index" />
    </View>
  );
}
