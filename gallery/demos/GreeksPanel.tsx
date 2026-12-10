import { View } from "nsh";
import { GreeksPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0442 GreeksPanel: the book's option greeks on a parameter readout, the one picked drawn against the underlying's price. */
export function Demo() {
  return (
    <View class="gap-6">
      <GreeksPanel greeks={[0.42, 0.031, -12.4, 8.1, 0.62]} curves={[[0.1, 0.2, 0.35, 0.5, 0.65, 0.8, 0.9], [0.01, 0.02, 0.03, 0.035, 0.03, 0.02, 0.01]]} ticks={sample.greek_ticks} />
      <GreeksPanel greeks={[0.42, 0.031, -12.4, 8.1, 0.62]} curves={[[0.1, 0.2, 0.35, 0.5, 0.65, 0.8, 0.9], [0.01, 0.02, 0.03, 0.035, 0.03, 0.02, 0.01]]} ticks={sample.greek_ticks} value={1} variant="paper" />
    </View>
  );
}
