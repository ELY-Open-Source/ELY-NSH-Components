import { View } from "nsh";
import { DeviceTile } from "ely/home";

/** 1524 DeviceTile: one device in a framed tile tagged with its room: its name, an online dot, and a key to switch it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceTile name="Floor lamp" room="Lounge" checked connected />
      <DeviceTile name="Patio heater" room="Garden" variant="ruler" />
    </View>
  );
}
