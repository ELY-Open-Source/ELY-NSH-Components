import { View } from "nsh";
import { InviteAccept } from "ely/saas";
import { sample } from "../samples/saas";

/** 1056 InviteAccept: an invitation to join: the workspace, who sent it and with what role, the people already there, and keys to join or decline. */
export function Demo() {
  return (
    <View class="gap-6">
      <InviteAccept workspace={sample.workspaces[0]} inviter={sample.people[0]} role={sample.roles[1]} members={sample.people} />
      <InviteAccept workspace={sample.workspaces[1]} inviter={sample.people[2]} role={sample.roles[2]} members={sample.people} variant="rail" />
    </View>
  );
}
