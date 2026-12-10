import { View } from "nsh";
import { ValuationMetrics } from "ely/finance";
import { sample } from "../samples/finance";

/** 0424 ValuationMetrics: valuation multiples against the sector median on a radar, each multiple and its percentile listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <ValuationMetrics company={[0.72, 0.64, 0.9, 0.8, 0.7, 0.55]} sector={[0.5, 0.48, 0.42, 0.45, 0.5, 0.5]} figures={sample.multiples} />
      <ValuationMetrics company={[0.72, 0.64, 0.9, 0.8, 0.7, 0.55]} sector={[0.5, 0.48, 0.42, 0.45, 0.5, 0.5]} figures={sample.multiples} variant="outline" />
    </View>
  );
}
