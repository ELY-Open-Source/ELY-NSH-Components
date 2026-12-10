import { View } from "nsh";
import { AllergyList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0824 AllergyList: what a patient reacts to: each allergen with its reaction and a severity word, a warning while any is severe, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <AllergyList allergens={sample.allergens} reactions={sample.reactions} severities={[2, 1, 0]} />
      <AllergyList allergens={sample.allergens.slice(1)} reactions={sample.reactions.slice(1)} severities={[1, 0]} variant="index" />
    </View>
  );
}
