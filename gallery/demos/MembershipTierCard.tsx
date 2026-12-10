import { View } from "nsh";
import { MembershipTierCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0670 MembershipTierCard: the member's tier among the tiers as stops, a ring of how near the next one is, and the perks the current tier holds. */
export function Demo() {
  return (
    <View class="gap-6">
      <MembershipTierCard tiers={sample.tiers} value={1} progress={0.42} perks={sample.perks} />
      <MembershipTierCard tiers={sample.tiers} value={2} progress={0.8} perks={sample.perks} variant="ink" />
    </View>
  );
}
