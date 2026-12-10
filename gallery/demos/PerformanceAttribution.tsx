import { View } from "nsh";
import { PerformanceAttribution } from "ely/finance";
import { sample } from "../samples/finance";

/** 0415 PerformanceAttribution: excess return taken apart: allocation, selection and interaction per sector as a pivot shaded by contribution. */
export function Demo() {
  return (
    <View class="gap-6">
      <PerformanceAttribution sectors={sample.sectors} effects={[[12, 30, -2], [-8, 14, 1], [5, -11, 0], [3, 6, 1], [-4, 9, -1], [2, -3, 0], [6, 2, 0], [-1, 4, 0], [0, -2, 0], [1, 1, 0]]} total={sample.excess} />
      <PerformanceAttribution sectors={sample.sectors} effects={[[12, 30, -2], [-8, 14, 1], [5, -11, 0]]} total={sample.excess} variant="plain" />
    </View>
  );
}
