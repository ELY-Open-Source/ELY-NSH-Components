import { View } from "nsh";
import { StressTestTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0441 StressTestTable: historical and hypothetical shocks with their portfolio impact, the impacts ranked as bars beside the table. */
export function Demo() {
  return (
    <View class="gap-6">
      <StressTestTable scenarios={sample.scenarios} impacts={[-18.2, -11.4, -6.9, -3.1, 2.4]} rows={sample.stress_rows} />
      <StressTestTable scenarios={sample.scenarios} impacts={[-18.2, -11.4, -6.9, -3.1, 2.4]} rows={sample.stress_rows} variant="outline" />
    </View>
  );
}
