import { View } from "nsh";
import { WaterUsage } from "ely/home";
import { sample } from "../samples/home";

/** 1569 WaterUsage: the water used this week against last, day by day, under the week's total. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaterUsage total={1240} values={sample.water_values} />
      <WaterUsage total={1240} values={sample.water_values} variant="stacked" />
    </View>
  );
}
