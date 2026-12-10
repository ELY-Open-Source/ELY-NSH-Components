import { View } from "nsh";
import { TankLevel } from "ely/industry";

/** 2186 TankLevel: a tank's level: its name with the volume held of the capacity, the fill as a column of segments, and the high and low alarms lit when crossed. */
export function Demo() {
  return (
    <View class="gap-6">
      <TankLevel name="T-101" level={62.4} capacity={120} high={0.9} low={0.15} unit="m³" />
      <TankLevel name="T-204" level={9.5} capacity={80} high={0.85} low={0.2} unit="m³" variant="dot" />
    </View>
  );
}
