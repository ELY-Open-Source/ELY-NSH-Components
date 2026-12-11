import { View } from "nsh";
import { NodalPriceMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2362 NodalPriceMap: nodal prices: each node placed on the network and sized by its price, and the dearest nodes in a table to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <NodalPriceMap nodes={sample.nodes} points={sample.node_points} />
      <NodalPriceMap nodes={sample.nodes} points={sample.node_points} variant="scatter" />
    </View>
  );
}
