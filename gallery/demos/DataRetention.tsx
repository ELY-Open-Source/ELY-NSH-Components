import { View } from "nsh";
import { DataRetention } from "ely/saas";
import { sample } from "../samples/saas";

/** 1137 DataRetention: how long each kind of record is kept: a kind picked, its days dragged on a slider, the policy for every kind in a list, and a warning that older records are deleted for good. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataRetention kinds={sample.retention_kinds} days={sample.retention_days} max={730} />
      <DataRetention kinds={sample.retention_kinds} days={sample.retention_days} max={730} variant="steps" />
    </View>
  );
}
