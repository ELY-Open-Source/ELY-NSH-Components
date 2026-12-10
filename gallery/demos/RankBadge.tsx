import { View } from "nsh";
import { RankBadge } from "ely/game";

/** 2142 RankBadge: a competitive rank as a stamp: the tier's mark, the tier and division, and the division's steps lit. */
export function Demo() {
  return (
    <View class="gap-6">
      <RankBadge tier={4} division={2} />
      <RankBadge tier={1} division={4} variant="mark" size="small" />
      <RankBadge tier={6} division={1} size="large" />
    </View>
  );
}
