import { View } from "nsh";
import { DeviceDetail } from "ely/home";
import { sample } from "../samples/home";

/** 1600 DeviceDetail: one device's facts: its model, firmware, address, protocol and when it was added, with keys to rename, move or remove it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceDetail name="Hall motion sensor" details={sample.device_facts} />
      <DeviceDetail name="Hall motion sensor" details={sample.device_facts} variant="cells" />
    </View>
  );
}
