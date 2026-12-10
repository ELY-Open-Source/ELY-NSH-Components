import { View } from "nsh";
import { NetworkTopology } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1250 NetworkTopology: a cloud network laid out as an outline: counts of networks, subnets and hosts, every network, subnet and host with its address range and zone, and the chosen row's facts. */
export function Demo() {
  return (
    <View class="gap-6">
      <NetworkTopology names={sample.net_names} depths={sample.net_depths} cidrs={sample.net_cidrs} zones={sample.net_zones} />
      <NetworkTopology names={sample.net_names} depths={sample.net_depths} cidrs={sample.net_cidrs} zones={sample.net_zones} variant="outline" />
    </View>
  );
}
