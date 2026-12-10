import { View } from "nsh";
import { WorkspaceCreate } from "ely/saas";
import { sample } from "../samples/saas";

/** 1054 WorkspaceCreate: a new workspace: its name, the web address made from it and editable, and the team's size picked from cards. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkspaceCreate domain={sample.domain} sizes={sample.team_sizes} />
      <WorkspaceCreate domain={sample.domain} sizes={sample.team_sizes} variant="bare" size="large" />
    </View>
  );
}
