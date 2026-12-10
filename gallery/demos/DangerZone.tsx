import { View } from "nsh";
import { DangerZone } from "ely/saas";
import { sample } from "../samples/saas";

/** 1138 DangerZone: the actions that cannot be undone, fenced apart: archive the workspace after a confirm, and delete it by typing its name and holding a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <DangerZone workspace={sample.workspace_slug} />
      <DangerZone workspace={sample.workspace_slug} variant="plain" />
    </View>
  );
}
