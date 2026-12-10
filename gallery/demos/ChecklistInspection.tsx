import { View } from "nsh";
import { ChecklistInspection } from "ely/industry";
import { sample } from "../samples/industry";

/** 2215 ChecklistInspection: a round's inspection checklist: the asset, each check with what to look for, a remark, and a key to file it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChecklistInspection asset="P-101A Feed pump" items={sample.checks} hints={sample.check_hints} />
      <ChecklistInspection asset="CV-2 Packing" items={sample.checks} hints={sample.check_hints} variant="card" />
    </View>
  );
}
