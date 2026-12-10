import { View } from "nsh";
import { PlayCountBadge } from "ely/media";

/** 2013 PlayCountBadge: how often something was played: a play glyph, the count shortened to K or M in a badge, and a spark of the last weeks. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlayCountBadge plays={12500} trend={[3, 5, 4, 8, 12]} />
      <PlayCountBadge plays={2400000} trend={[40, 52, 61, 58, 70]} variant="outline" size="large" />
    </View>
  );
}
