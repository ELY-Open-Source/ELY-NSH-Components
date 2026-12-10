import { View } from "nsh";
import { DeviceStateTrigger } from "ely/home";
import { sample } from "../samples/home";

/** 1584 DeviceStateTrigger: run when a device changes: the device found by name, the state it turns to, and how long it must stay so. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceStateTrigger devices={sample.device_names} state={2} minutes={5} />
      <DeviceStateTrigger devices={sample.device_names} state={0} minutes={0} variant="card" />
    </View>
  );
}
