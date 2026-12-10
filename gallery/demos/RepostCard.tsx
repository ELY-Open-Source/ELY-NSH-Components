import { View } from "nsh";
import { RepostCard } from "ely/social";
import { sample } from "../samples/social";

/** 1867 RepostCard: a post shared on: who reposted it and what they added, then the original post on a card of its own with a key to open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RepostCard reposter={sample.people[2]} comment={sample.repost_comment} author={sample.people[1]} text={sample.post_text} time="6 h" />
      <RepostCard reposter={sample.people[3]} comment="" author={sample.people[0]} text={sample.post_text} time="1 d" variant="ink" />
    </View>
  );
}
