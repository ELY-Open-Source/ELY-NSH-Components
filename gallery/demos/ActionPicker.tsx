import { View } from "nsh";
import { ActionPicker } from "ely/home";
import { sample } from "../samples/home";

/** 1580 ActionPicker: what an automation does: the device, whether it turns on, off or to a level, and the level. */
export function Demo() {
  return (
    <View class="gap-6">
      <ActionPicker devices={sample.device_names} device="0" level={60} />
      <ActionPicker devices={sample.device_names} device="2" level={20} variant="quiet" />
    </View>
  );
}
