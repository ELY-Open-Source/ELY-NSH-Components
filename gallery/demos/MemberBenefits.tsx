import { View } from "nsh";
import { MemberBenefits } from "ely/media";
import { sample } from "../samples/media";

/** 2034 MemberBenefits: what members get: each benefit with a tick and a line, those of higher tiers locked with the tier that opens them. */
export function Demo() {
  return (
    <View class="gap-6">
      <MemberBenefits benefits={sample.benefits} details={sample.benefit_details} tiers={[0, 1, 1, 2]} tier={1} />
      <MemberBenefits benefits={sample.benefits} details={sample.benefit_details} tiers={[0, 1, 1, 2]} tier={0} variant="card" />
    </View>
  );
}
