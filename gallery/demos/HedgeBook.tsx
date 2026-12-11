import { View } from "nsh";
import { HedgeBook } from "ely/energy";
import { sample } from "../samples/energy";

/** 2366 HedgeBook: the hedge book: the share of exposure hedged in a ring, and each hedge with its instrument, tenor, volume and price, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <HedgeBook ratio={68} hedges={sample.hedges} />
      <HedgeBook ratio={41} hedges={sample.hedges} variant="ticks" />
    </View>
  );
}
