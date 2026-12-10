import { View } from "nsh";
import { GainStaging } from "ely/audio";
import { sample } from "../samples/audio";

/** 1304 GainStaging: the level at each stage of a channel: a table of stages with their in and out levels, a meter per stage, and a warning on any stage over the ceiling. */
export function Demo() {
  return (
    <View class="gap-6">
      <GainStaging stages={sample.stage_names} inputs={sample.stage_inputs} outputs={sample.stage_outputs} ceiling={-6} />
      <GainStaging stages={sample.stage_names} inputs={sample.stage_inputs} outputs={sample.stage_outputs} ceiling={-1} variant="mono" />
    </View>
  );
}
