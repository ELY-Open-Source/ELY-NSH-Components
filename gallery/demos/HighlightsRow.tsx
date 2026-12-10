import { View } from "nsh";
import { HighlightsRow } from "ely/social";
import { sample } from "../samples/social";

/** 1887 HighlightsRow: saved story highlights along a profile: each cover with its name, a vermilion reticle on the one chosen, and a new key at the end. */
export function Demo() {
  return (
    <View class="gap-6">
      <HighlightsRow names={sample.highlights} covers={sample.photos} />
      <HighlightsRow names={sample.highlights} covers={sample.photos} variant="film" />
    </View>
  );
}
