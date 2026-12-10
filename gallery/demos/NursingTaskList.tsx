import { View } from "nsh";
import { NursingTaskList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0865 NursingTaskList: a nurse's tasks on a board of due, doing and done, each moved along as it goes, with the overdue count on a lamp. */
export function Demo() {
  return (
    <View class="gap-6">
      <NursingTaskList tasks={sample.nurse_tasks} lanes={[0, 0, 1, 0, 2, 1]} overdue={1} />
      <NursingTaskList tasks={sample.nurse_tasks} lanes={[0, 0, 1, 0, 2, 1]} overdue={0} variant="lanes" />
    </View>
  );
}
