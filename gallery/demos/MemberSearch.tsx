import { View } from "nsh";
import { MemberSearch } from "ely/social";
import { sample } from "../samples/social";

/** 1917 MemberSearch: finding a member: a search line, role chips to narrow it, the count found, and the matches with their roles. */
export function Demo() {
  return (
    <View class="gap-6">
      <MemberSearch names={sample.people} roles={sample.member_roles} />
      <MemberSearch names={sample.people} roles={sample.member_roles} variant="index" />
    </View>
  );
}
