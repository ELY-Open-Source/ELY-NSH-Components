import { View } from "nsh";
import { HvacContainer } from "ely/energy";
import { sample } from "../samples/energy";

/** 2346 HvacContainer: container climate: a switch for the HVAC, the temperature to hold, and the temperatures and humidity inside and out. */
export function Demo() {
  return (
    <View class="gap-6">
      <HvacContainer running={true} setpoint={23} readings={sample.hvac_readings} />
      <HvacContainer setpoint={25} readings={sample.hvac_readings} variant="dot" />
    </View>
  );
}
