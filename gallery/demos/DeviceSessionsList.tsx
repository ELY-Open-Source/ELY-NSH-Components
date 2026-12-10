import { View } from "nsh";
import { DeviceSessionsList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0468 DeviceSessionsList: devices signed in to the account with where and when each was last seen, every other one signed out after a confirm. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceSessionsList devices={sample.devices} details={sample.device_details} />
      <DeviceSessionsList devices={sample.devices} details={sample.device_details} variant="index" size="small" />
    </View>
  );
}
