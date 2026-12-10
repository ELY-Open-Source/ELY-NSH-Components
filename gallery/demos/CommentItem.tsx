import { View } from "nsh";
import { CommentItem } from "ely/social";
import { sample } from "../samples/social";

/** 1869 CommentItem: one comment: the avatar on a rail, name and time, the text, a like key with its count, a reply key, and a link to its replies. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommentItem author={sample.people[0]} src={sample.avatar} text={sample.comments[0]} time="2 h" likes={14} replies={3} />
      <CommentItem author={sample.people[1]} text={sample.comments[1]} time="4 h" likes={0} replies={0} variant="square" />
    </View>
  );
}
