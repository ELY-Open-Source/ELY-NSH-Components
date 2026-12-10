import { View } from "nsh";
import { WorkspacePicker } from "ely/saas";
import { sample } from "../samples/saas";

/** 1055 WorkspacePicker: choosing a workspace: a search over the workspaces this account belongs to as cards with their plan and members, and a key to create another. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkspacePicker names={sample.workspaces} details={sample.workspace_details} />
      <WorkspacePicker names={sample.workspaces} details={sample.workspace_details} variant="masonry" />
    </View>
  );
}
