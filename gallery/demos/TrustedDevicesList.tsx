import { View } from "nsh";
import { TrustedDevicesList } from "ely/banking";
import { sample } from "../samples/banking";

/** 0583 TrustedDevicesList: the devices trusted to sign in, each with when it was last seen, this one tagged; a picked one removed after a confirm. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrustedDevicesList devices={sample.login_devices} seen={sample.device_seen} current={0} />
      <TrustedDevicesList devices={sample.login_devices} seen={sample.device_seen} current={1} variant="index" />
    </View>
  );
}
