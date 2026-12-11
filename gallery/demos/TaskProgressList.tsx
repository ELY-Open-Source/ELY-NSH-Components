import { View } from "nsh";
import { TaskProgressList } from "ely/ai";
import { sample } from "../samples/ai";

/** 2550 TaskProgressList: the agent's tasks in flight: how many are queued, running, done and failed, then each task with its state and how far along it is. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaskProgressList tasks={sample.task_names} progress={[100, 100, 64, 12, 0]} states={[2, 2, 1, 1, 0]} />
      <TaskProgressList tasks={sample.task_names} progress={[100, 30, 100, 0, 0]} states={[2, 3, 2, 0, 0]} variant="fill" />
    </View>
  );
}
