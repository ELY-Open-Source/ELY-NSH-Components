import { View } from "nsh";
import { GroupCallGrid } from "ely/social";
import { sample } from "../samples/social";

/** 1927 GroupCallGrid: a group call: the people as tiles with the speaker framed in vermilion, a count of those in the call, and the call keys under them. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupCallGrid names={sample.people} sources={["", "", "", ""]} muted={[1]} speaker={0} />
      <GroupCallGrid names={sample.people} sources={["", "", "", ""]} muted={[0, 3]} speaker={2} variant="spotlight" />
    </View>
  );
}
