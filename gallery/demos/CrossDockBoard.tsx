import { View } from "nsh";
import { CrossDockBoard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0736 CrossDockBoard: goods passing straight through: flows from inbound to outbound doors drawn as bands, and the transfers in a table that opens each. */
export function Demo() {
  return (
    <View class="gap-6">
      <CrossDockBoard nodes={sample.dock_nodes} links={sample.dock_links} rows={sample.transfers} />
      <CrossDockBoard nodes={sample.dock_nodes} links={sample.dock_links} rows={sample.transfers} variant="ruled" />
    </View>
  );
}
