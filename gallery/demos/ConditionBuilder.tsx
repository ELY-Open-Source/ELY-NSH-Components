import { View } from "nsh";
import { ConditionBuilder } from "ely/home";
import { sample } from "../samples/home";

/** 1579 ConditionBuilder: the conditions that must hold before an automation runs, as rules joined by all or any, read back below. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConditionBuilder fields={sample.condition_fields} />
      <ConditionBuilder fields={sample.condition_fields} variant="inset" />
    </View>
  );
}
