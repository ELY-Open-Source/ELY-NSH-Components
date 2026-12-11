import { View } from "nsh";
import { SocialBenefits } from "ely/gov";
import { sample } from "../samples/gov";

/** 2520 SocialBenefits: the benefits a household can claim: the benefits side by side by amount, who qualifies and how to apply, the best fit marked, and a note on documents. */
export function Demo() {
  return (
    <View class="gap-6">
      <SocialBenefits benefits={sample.benefits} features={sample.benefit_rows} values={sample.benefit_cells} pick={1} />
      <SocialBenefits benefits={sample.benefits} features={sample.benefit_rows} values={sample.benefit_cells} pick={1} variant="columns" />
    </View>
  );
}
