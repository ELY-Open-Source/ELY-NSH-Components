import { View } from "nsh";
import { EnergyThroughput } from "ely/energy";
import { sample } from "../samples/energy";

/** 2350 EnergyThroughput: energy through the battery: the energy charged and discharged, and where it came from and went as flows. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnergyThroughput totals={sample.throughput_totals} nodes={sample.flow_nodes} links={sample.flow_links} />
      <EnergyThroughput totals={sample.throughput_totals} nodes={sample.flow_nodes} links={sample.flow_links} variant="ruled" />
    </View>
  );
}
