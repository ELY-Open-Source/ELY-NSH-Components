import { View } from "nsh";
import { ConditionNode } from "ely/ai";
import { sample } from "../samples/ai";

/** 2607 ConditionNode: a branch on the board: rules on the data joined by all or any, and lamps for which way the last run went. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConditionNode fields={sample.cond_fields} result={1} />
      <ConditionNode fields={sample.cond_fields} result={2} variant="signal" />
    </View>
  );
}
