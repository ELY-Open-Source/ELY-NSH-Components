import { View } from "nsh";
import { BatteryRangeCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1775 BatteryRangeCard: how far the charge will go: the battery charging or not, the range and ride time left, and a warning when it is low. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatteryRangeCard charge={0.64} details={sample.range_details} />
      <BatteryRangeCard charge={0.12} charging details={sample.range_details} variant="bar" />
    </View>
  );
}
