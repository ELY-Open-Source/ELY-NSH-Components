import { View } from "nsh";
import { NonconformanceReport } from "ely/industry";

/** 2247 NonconformanceReport: a nonconformance to raise: what is wrong, how severe, what to do with the parts, evidence files, and a key to raise it. */
export function Demo() {
  return (
    <View class="gap-6">
      <NonconformanceReport part="Bracket B-12" number="NCR-310" />
      <NonconformanceReport part="Housing H-4" number="NCR-311" variant="bare" />
    </View>
  );
}
