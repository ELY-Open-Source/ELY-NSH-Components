import { View } from "nsh";
import { GrowthChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0869 GrowthChart: a child's growth against the reference curves: the 3rd, 50th and 97th percentile lines by age, the child's own measures over them, and where the latest falls. */
export function Demo() {
  return (
    <View class="gap-6">
      <GrowthChart ages={sample.growth_ages} curves={sample.growth_curves} child={sample.growth_child} unit="cm" percentile={42} />
      <GrowthChart ages={sample.growth_ages} curves={sample.growth_curves} child={sample.growth_child} unit="cm" percentile={42} variant="area" />
    </View>
  );
}
