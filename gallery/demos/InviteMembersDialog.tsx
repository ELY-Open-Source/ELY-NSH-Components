import { View } from "nsh";
import { InviteMembersDialog } from "ely/saas";

/** 1084 InviteMembersDialog: inviting people by email with a role each, and a note of how many paid seats are left before the invites go out. */
export function Demo() {
  return (
    <View class="gap-6">
      <InviteMembersDialog open={false} seats={4} variant="inline" />
      <InviteMembersDialog open={false} seats={0} variant="inline" />
    </View>
  );
}
