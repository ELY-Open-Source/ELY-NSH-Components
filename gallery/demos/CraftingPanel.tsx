import { View } from "nsh";
import { CraftingPanel } from "ely/game";
import { sample } from "../samples/game";

/** 2115 CraftingPanel: crafting: the recipes to pick from, what the chosen one needs against what is held, how many to make, and a craft key held back until everything is there. */
export function Demo() {
  return (
    <View class="gap-6">
      <CraftingPanel recipes={sample.recipes} materials={sample.materials} have={[6, 2, 9]} need={[2, 1, 3]} />
      <CraftingPanel recipes={sample.recipes} materials={sample.materials} have={[1, 0, 9]} need={[2, 1, 3]} variant="cells" />
    </View>
  );
}
