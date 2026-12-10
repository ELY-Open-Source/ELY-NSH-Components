import { View } from "nsh";
import { ContainerTracker } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0712 ContainerTracker: a sea container: its number on a lit readout, the vessel, the ports of its voyage on a rail with the leg it is on, and the seal number. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContainerTracker number={sample.container} vessel={sample.vessel} ports={sample.ports} times={sample.port_times} leg={1} seal={sample.seal} />
      <ContainerTracker number={sample.container} vessel={sample.vessel} ports={sample.ports} times={sample.port_times} leg={2} seal={sample.seal} variant="lcd" />
    </View>
  );
}
