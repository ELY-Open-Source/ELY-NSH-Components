import { View } from "nsh";
import { DegradationTrend } from "ely/energy";
import { sample } from "../samples/energy";

/** 2331 DegradationTrend: module degradation: the yearly rate, a note once capacity falls below the warranty, and capacity against the warranty line by year. */
export function Demo() {
  return (
    <View class="gap-6">
      <DegradationTrend rate={-0.48} years={sample.years} measured={[100, 99.5, 99.0, 98.6, 98.1]} warranty={[100, 97.5, 96.8, 96.1, 95.4]} />
      <DegradationTrend rate={-0.91} years={sample.years} measured={[100, 98.4, 97.1, 95.9, 94.6]} warranty={[100, 97.5, 96.8, 96.1, 95.4]} variant="area" />
    </View>
  );
}
