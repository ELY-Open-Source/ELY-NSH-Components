import { View } from "nsh";
import { TeamDetail } from "ely/saas";
import { sample } from "../samples/saas";

/** 1088 TeamDetail: one team: its name and size, then tabs for the people with their presence, the projects it owns, and its settings with a key to leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <TeamDetail name={sample.teams[0]} members={sample.people} statuses={sample.presence} projects={sample.projects} />
      <TeamDetail name={sample.teams[1]} members={sample.people} statuses={sample.presence} projects={sample.projects} variant="folder" />
    </View>
  );
}
