import { View } from "nsh";
import { ContainerLogs } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1241 ContainerLogs: a pod's container logs: a pick of container, a key to copy what shows, and that container's lines with level filters and follow. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContainerLogs containers={sample.containers} owners={sample.log_containers} lines={sample.container_lines} />
      <ContainerLogs containers={sample.containers} owners={sample.log_containers} lines={sample.container_lines} variant="bare" />
    </View>
  );
}
