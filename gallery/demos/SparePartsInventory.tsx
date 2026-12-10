import { View } from "nsh";
import { SparePartsInventory } from "ely/industry";
import { sample } from "../samples/industry";

/** 2210 SparePartsInventory: spare parts on hand: how many are below their minimum, each part's bin, stock and minimum in a table, and a key to reorder the chosen part. */
export function Demo() {
  return (
    <View class="gap-6">
      <SparePartsInventory rows={sample.parts} low={[1, 4]} />
      <SparePartsInventory rows={sample.parts} low={[]} variant="striped" />
    </View>
  );
}
