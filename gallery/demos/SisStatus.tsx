import { View } from "nsh";
import { SisStatus } from "ely/industry";
import { sample } from "../samples/industry";

/** 2276 SisStatus: the safety instrumented system: each safety function with its state — healthy, bypassed or tripped — when its proof test falls due, and how many stand bypassed. */
export function Demo() {
  return (
    <View class="gap-6">
      <SisStatus functions={sample.sifs} states={[0, 0, 1, 0, 2]} due={sample.sif_due} />
      <SisStatus functions={sample.sifs} states={[0, 0, 0, 0, 0]} due={sample.sif_due} variant="accent" />
    </View>
  );
}
