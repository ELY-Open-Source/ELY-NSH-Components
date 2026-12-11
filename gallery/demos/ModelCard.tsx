import { View } from "nsh";
import { ModelCard } from "ely/ai";
import { sample } from "../samples/ai";

/** 2585 ModelCard: one model: its name and version, what it is for, its strengths on a radar, its limits and prices, and a key to try it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModelCard name={sample.card_model} version="2.1" about={sample.card_about} scores={[9, 8.5, 6, 5, 4]} facts={sample.card_facts} />
      <ModelCard name={sample.card_model_2} version="1.4" about={sample.card_about_2} scores={[6, 6.5, 7, 9, 9]} facts={sample.card_facts_2} variant="outline" />
    </View>
  );
}
