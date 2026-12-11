import { View } from "nsh";
import { EmergencyCommand } from "ely/gov";
import { sample } from "../samples/gov";

/** 2451 EmergencyCommand: the emergency command board: the incident and its response level, the headline figures, and the response tasks moved across a board. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmergencyCommand incident={sample.incident} level={2} figures={sample.command_figures} tasks={sample.response_tasks} lanes={[0, 1, 1, 2, 3, 0]} />
      <EmergencyCommand incident={sample.incident} level={3} figures={sample.command_figures} tasks={sample.response_tasks} lanes={[0, 1, 1, 2, 3, 0]} variant="lanes" />
    </View>
  );
}
