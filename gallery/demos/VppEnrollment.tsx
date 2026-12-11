import { View } from "nsh";
import { VppEnrollment } from "ely/energy";
import { sample } from "../samples/energy";

/** 2391 VppEnrollment: joining a virtual power plant: the steps to join, the devices to put in with what each earns, consent to be controlled, and a key to join. */
export function Demo() {
  return (
    <View class="gap-6">
      <VppEnrollment devices={sample.vpp_devices} earnings={sample.vpp_earnings} step={1} />
      <VppEnrollment devices={sample.vpp_devices} earnings={sample.vpp_earnings} step={2} variant="numbered" />
    </View>
  );
}
