import { View } from "nsh";
import { MatchingAnimation } from "ely/travel";

/** 1734 MatchingAnimation: finding a driver: a ring of blocks turning, a scanning bar, how long the search has run, and a key to stop looking. */
export function Demo() {
  return (
    <View class="gap-6">
      <MatchingAnimation searched={35} drivers={4} />
      <MatchingAnimation searched={70} drivers={9} variant="dots" />
    </View>
  );
}
