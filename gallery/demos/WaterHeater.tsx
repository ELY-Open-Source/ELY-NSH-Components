import { View } from "nsh";
import { WaterHeater } from "ely/home";

/** 1518 WaterHeater: the water heater: the tank temperature on a gauge, the set point, and the eco, boost or holiday mode. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaterHeater temperature={52} target={55} />
      <WaterHeater temperature={38} target={60} variant="meter" />
    </View>
  );
}
