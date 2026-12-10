import { View } from "nsh";
import { MarginCallAlert } from "ely/finance";
import { sample } from "../samples/finance";

/** 0440 MarginCallAlert: a margin call: what is owed and by when, counting down; deposit or reduce positions one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarginCallAlert terms={sample.call_terms} deadline={Date.now() + 26 * 3600e3} />
      <MarginCallAlert terms={sample.call_terms} deadline={Date.now() + 3 * 86400e3} variant="warning" />
    </View>
  );
}
