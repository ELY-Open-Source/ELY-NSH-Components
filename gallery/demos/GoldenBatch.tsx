import { View } from "nsh";
import { GoldenBatch } from "ely/industry";

/** 2294 GoldenBatch: a batch against the golden batch: each phase's measures for both on a radar, the batch's progress, and how closely it matches. */
export function Demo() {
  return (
    <View class="gap-6">
      <GoldenBatch batch="B-24117" golden={[1, 1, 1, 1, 1]} current={[0.96, 1.04, 0.98, 1.01, 0.97]} progress={55} score={96} />
      <GoldenBatch batch="B-24118" golden={[1, 1, 1, 1, 1]} current={[0.82, 1.21, 0.9, 1.15, 0.88]} progress={30} score={78} variant="outline" />
    </View>
  );
}
