import { View } from "nsh";
import { ExclusiveContentBadge } from "ely/media";
import { sample } from "../samples/media";

/** 2047 ExclusiveContentBadge: the mark on members-only work: a lock and the tier it is for, in an ink or accent badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExclusiveContentBadge tier={sample.tier_names[1]} />
      <ExclusiveContentBadge tier={sample.tier_names[2]} variant="accent" size="large" />
    </View>
  );
}
