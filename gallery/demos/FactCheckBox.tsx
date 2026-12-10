import { View } from "nsh";
import { FactCheckBox } from "ely/media";
import { sample } from "../samples/media";

/** 1972 FactCheckBox: a fact check: the claim and who made it, the verdict on a five-step scale, and the sources behind it. */
export function Demo() {
  return (
    <View class="gap-6">
      <FactCheckBox claim={sample.claim} claimant={sample.claimant} verdict={2} sources={sample.sources} />
      <FactCheckBox claim={sample.claim} claimant={sample.claimant} verdict={4} sources={sample.sources} variant="bars" />
    </View>
  );
}
