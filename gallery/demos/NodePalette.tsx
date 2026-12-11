import { View } from "nsh";
import { NodePalette } from "ely/ai";
import { sample } from "../samples/ai";

/** 2604 NodePalette: the nodes to add: a search, and the node kinds grouped by category, each added to the board when picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <NodePalette groups={sample.palette_groups} nodes={sample.palette_nodes} members={[0, 0, 1, 1, 1, 2, 2, 3]} />
      <NodePalette groups={sample.palette_groups} nodes={sample.palette_nodes} members={[0, 0, 1, 1, 1, 2, 2, 3]} variant="ink" />
    </View>
  );
}
