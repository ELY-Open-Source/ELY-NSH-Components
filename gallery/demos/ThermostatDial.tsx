import { View } from "nsh";
import { ThermostatDial } from "ely/home";

/** 1505 ThermostatDial: the thermostat: a dial for the set point, the room temperature now, and the heat, cool, auto or off mode. */
export function Demo() {
  return (
    <View class="gap-6">
      <ThermostatDial target={21} current="19.5" mode={0} />
      <ThermostatDial target={24} current="26.1" mode={1} variant="inverse" />
    </View>
  );
}
