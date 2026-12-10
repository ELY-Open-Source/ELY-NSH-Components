import { View } from "nsh";
import { GroupProjectBoard } from "ely/education";
import { sample } from "../samples/education";

/** 0966 GroupProjectBoard: a group's project tasks: the team, how much is done, and the tasks in to do, doing and done columns that move as work goes on, with a key under each column to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupProjectBoard project={sample.project} members={sample.project_members} tasks={sample.project_tasks} lanes={sample.project_lanes} />
      <GroupProjectBoard project={sample.project} members={sample.project_members} tasks={sample.project_tasks} lanes={sample.project_lanes} variant="lanes" />
    </View>
  );
}
