import { View } from "nsh";
import { ConnectivityStatus } from "ely/car";
import { sample } from "../samples/car";

/** 1727 ConnectivityStatus: the car's connection: signal bars, whether it is online, the network and data used, and a switch for the hotspot. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConnectivityStatus bars={4} connected values={sample.network_values} />
      <ConnectivityStatus bars={1} values={sample.network_values} checked variant="ink" />
    </View>
  );
}
