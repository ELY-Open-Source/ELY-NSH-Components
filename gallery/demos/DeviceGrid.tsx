import { View } from "nsh";
import { DeviceGrid } from "ely/home";
import { sample } from "../samples/home";

/** 1525 DeviceGrid: all devices as cards, with chips to show only some kinds. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceGrid kinds={sample.device_kinds} shown={sample.device_kinds} names={sample.device_names} states={sample.device_states} />
      <DeviceGrid kinds={sample.device_kinds} shown={sample.device_kinds} names={sample.device_names} states={sample.device_states} variant="masonry" />
    </View>
  );
}
