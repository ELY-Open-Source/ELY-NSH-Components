import { View } from "nsh";
import { TickerTape } from "ely/finance";
import { sample } from "../samples/finance";

/** 0363 TickerTape: quotes marching across a dot-matrix tape, a live lamp beside it; the arrows step to the next quote. */
export function Demo() {
  return (
    <View class="gap-6">
      <TickerTape quotes={sample.tape} live />
      <TickerTape quotes={sample.tape} variant="paper" size="small" />
    </View>
  );
}
