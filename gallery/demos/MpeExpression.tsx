import { View } from "nsh";
import { MpeExpression } from "ely/audio";
import { sample } from "../samples/audio";

/** 1328 MpeExpression: per-note expression for MPE: a pad for slide and pressure, a strip for pitch bend, the pressure as LEDs, and the bend range. */
export function Demo() {
  return (
    <View class="gap-6">
      <MpeExpression position={[0.4, 0.6]} bend={0.5} ranges={sample.bend_ranges} range={2} />
      <MpeExpression position={[0.7, 0.2]} bend={0.62} ranges={sample.bend_ranges} variant="scope" />
    </View>
  );
}
