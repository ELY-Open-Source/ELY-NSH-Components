import { View } from "nsh";
import { SetpointInput } from "ely/industry";

/** 2192 SetpointInput: a setpoint to enter: the value with its limits and unit, the process value beside it, how far apart they are, and a key to send it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SetpointInput tag="TIC-201" setpoint={80} pv={78.6} min={20} max={120} unit="°C" />
      <SetpointInput tag="PIC-114" setpoint={4.2} pv={4.35} min={0} max={10} unit="bar" variant="stepper" />
    </View>
  );
}
