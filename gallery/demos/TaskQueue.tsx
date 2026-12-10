import { View } from "nsh";
import { TaskQueue } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0733 TaskQueue: the floor's open tasks as a table narrowed by kind on a strip, each with its zone and due time; the next one taken with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaskQueue rows={sample.tasks} kinds={[1, 1, 2, 3, 4, 1]} />
      <TaskQueue rows={sample.tasks} kinds={[1, 1, 2, 3, 4, 1]} variant="striped" />
    </View>
  );
}
