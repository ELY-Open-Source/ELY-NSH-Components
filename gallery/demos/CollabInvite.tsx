import { View } from "nsh";
import { CollabInvite } from "ely/media";
import { sample } from "../samples/media";

/** 2027 CollabInvite: asking others to work on a video: who is on it already with their role, and an invite key opening addresses, a role for them and send. */
export function Demo() {
  return (
    <View class="gap-6">
      <CollabInvite names={sample.collaborators} roles={sample.collab_roles} />
      <CollabInvite names={sample.collaborators} roles={sample.collab_roles} variant="inline" />
    </View>
  );
}
