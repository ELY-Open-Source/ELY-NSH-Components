import { View } from "nsh";
import { TransitPass } from "ely/travel";
import { sample } from "../samples/travel";

/** 1756 TransitPass: the pass to scan at the gate: a QR code with the holder under it, the time it stays valid, and a line to turn the screen up. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransitPass code={sample.pass_code} holder={sample.pass_holder} until={sample.pass_until} />
      <TransitPass code={sample.pass_code} holder={sample.pass_holder} until={sample.pass_until} variant="accent" />
    </View>
  );
}
