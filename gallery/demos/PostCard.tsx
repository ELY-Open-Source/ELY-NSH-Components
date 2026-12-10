import { View } from "nsh";
import { PostCard } from "ely/social";
import { sample } from "../samples/social";

/** 1862 PostCard: one post on a card: the author's avatar, name, handle and time, the text folded to four lines, and like, comment and share keys with their counts. */
export function Demo() {
  return (
    <View class="gap-6">
      <PostCard author={sample.people[0]} handle={sample.handles[0]} src={sample.avatar} time="2 h" text={sample.post_text} counts={[128, 14, 6]} />
      <PostCard author={sample.people[1]} handle={sample.handles[1]} time="5 h" text={sample.post_text} counts={[9, 2, 0]} variant="rail" />
    </View>
  );
}
