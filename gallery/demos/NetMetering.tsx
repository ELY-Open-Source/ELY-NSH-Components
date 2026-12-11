import { View } from "nsh";
import { NetMetering } from "ely/energy";
import { sample } from "../samples/energy";

/** 2380 NetMetering: net metering: the net energy this period, energy imported and exported month by month, and the credits banked. */
export function Demo() {
  return (
    <View class="gap-6">
      <NetMetering net={214} months={sample.months} flows={sample.net_flows} credits={sample.net_credits} />
      <NetMetering net={-138} months={sample.months} flows={sample.net_flows} credits={sample.net_credits} variant="line" />
    </View>
  );
}
