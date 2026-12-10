import { View } from "nsh";
import { HubStatus } from "ely/home";
import { sample } from "../samples/home";

/** 1604 HubStatus: the hub: a lamp while it is online, its uptime, devices, CPU and memory, and a key held to restart it. */
export function Demo() {
  return (
    <View class="gap-6">
      <HubStatus connected values={sample.hub_values} />
      <HubStatus values={sample.hub_values} variant="ink" />
    </View>
  );
}
