import { View } from "nsh";
import { NearMissReport } from "ely/industry";

/** 2272 NearMissReport: reporting a near miss fast: what kind, what happened, where, whether to stay anonymous, and a key to send it. */
export function Demo() {
  return (
    <View class="gap-6">
      <NearMissReport site="North site" />
      <NearMissReport site="Harbour depot" variant="bare" />
    </View>
  );
}
