import { View } from "nsh";
import { EcoScore } from "ely/home";
import { sample } from "../samples/home";

/** 1573 EcoScore: the home's eco score as a lit ring, with tips to raise it. */
export function Demo() {
  return (
    <View class="gap-6">
      <EcoScore score={0.72} tips={sample.eco_tips} />
      <EcoScore score={0.35} tips={sample.eco_tips} variant="ink" />
    </View>
  );
}
