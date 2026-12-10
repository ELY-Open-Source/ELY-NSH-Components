import { View } from "nsh";
import { SponsorBadge } from "ely/media";
import { sample } from "../samples/media";

/** 2040 SponsorBadge: a sponsor's mark by a name: a badge for how long they have backed the creator, its card on hover with the tier and months. */
export function Demo() {
  return (
    <View class="gap-6">
      <SponsorBadge name={sample.fans[0]} tier={sample.tier_names[1]} months={14} />
      <SponsorBadge name={sample.fans[1]} tier={sample.tier_names[0]} months={3} variant="compact" />
    </View>
  );
}
