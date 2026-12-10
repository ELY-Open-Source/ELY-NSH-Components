import { View } from "nsh";
import { MeshTopology } from "ely/home";
import { sample } from "../samples/home";

/** 1605 MeshTopology: the mesh network as an outline: the hub, the routers under it, and the devices under each, with link quality and hops. */
export function Demo() {
  return (
    <View class="gap-6">
      <MeshTopology rows={sample.mesh_rows} depths={sample.mesh_depths} />
      <MeshTopology rows={sample.mesh_rows} depths={sample.mesh_depths} variant="outline" />
    </View>
  );
}
