import { View } from "nsh";
import { RevenueChart } from "ely/media";
import { sample } from "../samples/media";

/** 2025 RevenueChart: what a channel earns: ads, members, tips and shop stacked by month, with the total for the span. */
export function Demo() {
  return (
    <View class="gap-6">
      <RevenueChart months={sample.months_short} values={[[420, 510, 480, 620], [120, 140, 150, 170], [40, 65, 30, 80], [90, 60, 110, 140]]} currency="EUR" />
      <RevenueChart months={sample.months_short} values={[[420, 510, 480, 620], [120, 140, 150, 170], [40, 65, 30, 80], [90, 60, 110, 140]]} currency="EUR" variant="grouped" />
    </View>
  );
}
