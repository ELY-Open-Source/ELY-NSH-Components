import { View } from "nsh";
import { SpcChart } from "ely/industry";
import { sample } from "../samples/industry";

/** 2242 SpcChart: a control chart: subgroup means over time with the upper, centre and lower control lines, and a lamp when a point falls outside them. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpcChart means={[25.01, 24.98, 25.03, 25.0, 24.97, 25.06, 25.02, 24.99]} ticks={sample.subgroups} limits={[25.05, 25.0, 24.95]} unit="mm" />
      <SpcChart means={[25.0, 25.01, 24.99, 25.02, 25.0, 24.98, 25.01, 25.0]} ticks={sample.subgroups} limits={[25.05, 25.0, 24.95]} unit="mm" variant="area" />
    </View>
  );
}
