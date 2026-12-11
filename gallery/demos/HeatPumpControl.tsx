import { View } from "nsh";
import { HeatPumpControl } from "ely/energy";
import { sample } from "../samples/energy";

/** 2383 HeatPumpControl: the heat pump: a knob for the temperature, its mode, and the efficiency, outdoor and flow temperatures now. */
export function Demo() {
  return (
    <View class="gap-6">
      <HeatPumpControl setpoint={21} mode={0} readings={sample.heat_pump} />
      <HeatPumpControl setpoint={24.5} mode={1} readings={sample.heat_pump} variant="outline" />
    </View>
  );
}
