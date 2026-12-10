import { View } from "nsh";
import { RoundTimer } from "ely/game";

/** 2087 RoundTimer: the round's clock on a segment readout, the round of the best of, and a warning in the last ten seconds. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoundTimer seconds={95} round={3} rounds={7} />
      <RoundTimer seconds={9} round={7} rounds={7} variant="lcd" />
    </View>
  );
}
