import { View } from "nsh";
import { TurbineCard } from "ely/energy";
import { sample } from "../samples/energy";

/** 2325 TurbineCard: one wind turbine: its output against rating on a ring, its state, wind, rotor speed, pitch and yaw, and a key to open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TurbineCard name="WTG-14" state={sample.turbine_state} load={0.72} readings={sample.turbine_readings} />
      <TurbineCard name="WTG-03" state={sample.turbine_state} load={0.18} readings={sample.turbine_readings} variant="ink" />
    </View>
  );
}
