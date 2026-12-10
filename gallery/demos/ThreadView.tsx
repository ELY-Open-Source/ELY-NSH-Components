import { View } from "nsh";
import { ThreadView } from "ely/social";
import { sample } from "../samples/social";

/** 1905 ThreadView: a thread opened from a message: the first message on its own, the reply count on a rule, the replies, and a reply line. */
export function Demo() {
  return (
    <View class="gap-6">
      <ThreadView author={sample.people[2]} root={sample.short_message} authors={sample.people} replies={sample.comments} times={sample.comment_times} me={sample.people[1]} />
      <ThreadView author={sample.people[0]} root={sample.long_message} authors={sample.people} replies={sample.comments} times={sample.comment_times} me={sample.people[0]} variant="log" />
    </View>
  );
}
