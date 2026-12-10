import { View } from "nsh";
import { ModeratorTools } from "ely/social";
import { sample } from "../samples/social";

/** 1907 ModeratorTools: what a moderator can do to one member: warn, time out for a chosen span, kick after a question, and ban by holding the key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModeratorTools member={sample.people[3]} />
      <ModeratorTools member={sample.blocked[0]} variant="inset" />
    </View>
  );
}
