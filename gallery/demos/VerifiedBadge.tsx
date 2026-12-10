import { View } from "nsh";
import { VerifiedBadge } from "ely/social";
import { sample } from "../samples/social";

/** 1891 VerifiedBadge: a verified mark beside a name: the tick and its kind, with a hint that says who confirmed it and when. */
export function Demo() {
  return (
    <View class="gap-6">
      <VerifiedBadge kind={0} since={sample.verified_since} />
      <VerifiedBadge kind={2} since={sample.verified_since} variant="outline" size="large" />
    </View>
  );
}
