import { View } from "nsh";
import { PostMatchSummary } from "ely/game";
import { sample } from "../samples/game";

/** 2140 PostMatchSummary: after the match: won or lost with the final score, the player's numbers in a strip, their damage round by round, experience gained, and keys to play again or leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <PostMatchSummary won score="13–9" numbers={["21", "11", "6", "3 840"]} rounds={sample.round_names} damage={[180, 240, 90, 310, 220]} xp={64} />
      <PostMatchSummary score="7–13" numbers={["9", "14", "4", "1 920"]} rounds={sample.round_names} damage={[60, 140, 90, 40, 110]} xp={22} variant="line" />
    </View>
  );
}
