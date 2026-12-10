import { View } from "nsh";
import { DrumMachine } from "ely/audio";
import { sample } from "../samples/audio";

/** 1320 DrumMachine: a step drum machine: play and stop, the tempo, the pattern slots, and a row of sixteen steps per drum with an accent row. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrumMachine drums={sample.drum_names} steps={sample.drum_steps} patterns={sample.pattern_names} tempo={96} />
      <DrumMachine drums={sample.drum_names} steps={sample.drum_steps} patterns={sample.pattern_names} tempo={128} variant="ink" />
    </View>
  );
}
