import { View } from "nsh";
import { FpsCounter } from "ely/game";

/** 2179 FpsCounter: how fast the game runs: frames per second on a segment readout, each frame's time as bars against the budget, and the slowest frames in milliseconds. */
export function Demo() {
  return (
    <View class="gap-6">
      <FpsCounter fps={112} times={[6.1, 6.4, 7.0, 6.8, 7.9, 6.2, 6.6, 8.1, 6.9, 7.2]} budget={10} />
      <FpsCounter fps={58} times={[15.2, 16.9, 17.4, 16.1, 18.8]} budget={20} variant="lcd" />
    </View>
  );
}
