import { View } from "nsh";
import { NodeGraph } from "ely/video";
import { sample } from "../samples/video";

/** 1413 NodeGraph: the grade as a node graph: correctors patched in a chain to drag and cable, with the count of nodes and links. */
export function Demo() {
  return (
    <View class="gap-6">
      <NodeGraph nodes={sample.grade_nodes} />
      <NodeGraph nodes={sample.grade_nodes} variant="blueprint" />
    </View>
  );
}
