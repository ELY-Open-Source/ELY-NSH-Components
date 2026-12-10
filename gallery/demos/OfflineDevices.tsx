import { View } from "nsh";
import { OfflineDevices } from "ely/home";
import { sample } from "../samples/home";

/** 1609 OfflineDevices: the devices that stopped answering: a banner with how many and a key to try them all again, and each device with when it was last seen. */
export function Demo() {
  return (
    <View class="gap-6">
      <OfflineDevices names={sample.offline_names} seen={sample.offline_seen} />
      <OfflineDevices names={[]} seen={[]} variant="info" />
    </View>
  );
}
