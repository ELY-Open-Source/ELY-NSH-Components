import { View } from "nsh";
import { GearIndicator } from "ely/car";

/** 1617 GearIndicator: the gear selector's position as a column of lit legends, and the gear held in drive. */
export function Demo() {
  return (
    <View class="gap-6">
      <GearIndicator gear={3} step={4} />
      <GearIndicator gear={0} step={1} variant="ink" />
    </View>
  );
}
