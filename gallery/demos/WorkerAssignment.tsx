import { View } from "nsh";
import { WorkerAssignment } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0734 WorkerAssignment: who works where on this shift: the zones on a strip, the crew ticked into the chosen zone, and how many each zone has as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkerAssignment zones={sample.zones} crew={sample.crew} assigned={[1, 1, 2, 3, 0, 2]} />
      <WorkerAssignment zones={sample.zones} crew={sample.crew} assigned={[1, 1, 2, 3, 0, 2]} variant="card" />
    </View>
  );
}
