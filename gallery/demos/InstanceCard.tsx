import { View } from "nsh";
import { InstanceCard } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1237 InstanceCard: one virtual machine on a card: its name, type and region, a lamp for its state, CPU, memory and disk readings, a CPU trace, and a split key to connect or act on it. */
export function Demo() {
  return (
    <View class="gap-6">
      <InstanceCard name={sample.instance_name} machine={sample.instance_type} region={sample.instance_region} cpu={sample.cpu_trace} usage={sample.instance_usage} />
      <InstanceCard name={sample.instance_name} machine={sample.instance_type} region={sample.instance_region} state={1} cpu={sample.cpu_trace} usage={sample.instance_usage} variant="rail" />
    </View>
  );
}
