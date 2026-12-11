import { View } from "nsh";
import { DriftDetection } from "ely/ai";
import { sample } from "../samples/ai";

/** 2638 DriftDetection: inputs drifting from what the model saw before: the drift score on a dial, each feature's spread then and now, and a lamp once it passes the limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriftDetection score={0.31} limit={0.25} groups={sample.drift_groups} values={[[120, 180, 210, 240, 300], [160, 240, 300, 360, 520], [2, 3, 3, 4, 6], [2, 3, 4, 4, 5]]} />
      <DriftDetection score={0.08} limit={0.25} groups={sample.drift_groups} values={[[120, 180, 210, 240, 300], [130, 175, 220, 250, 310], [2, 3, 3, 4, 6], [2, 3, 3, 4, 5]]} variant="points" />
    </View>
  );
}
