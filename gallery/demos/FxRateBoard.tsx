import { View } from "nsh";
import { FxRateBoard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0376 FxRateBoard: currency pairs on a board of segment readouts, bid and ask side by side, a pair's move flashing its lamp. */
export function Demo() {
  return (
    <View class="gap-6">
      <FxRateBoard pairs={sample.pairs} rates={sample.rates} rising={[0, 2]} />
      <FxRateBoard pairs={sample.pairs} rates={sample.rates} rising={[1]} variant="lcd" size="small" />
    </View>
  );
}
