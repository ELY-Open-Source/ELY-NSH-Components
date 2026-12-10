import { View } from "nsh";
import { MembersTable } from "ely/saas";
import { sample } from "../samples/saas";

/** 1083 MembersTable: the people in a workspace: a search and a role filter over a table of name, email, role and last activity, with a key to invite more. */
export function Demo() {
  return (
    <View class="gap-6">
      <MembersTable names={sample.people} emails={sample.emails} roles={sample.member_roles} active={sample.last_active} />
      <MembersTable names={sample.people} emails={sample.emails} roles={sample.member_roles} active={sample.last_active} variant="striped" />
    </View>
  );
}
