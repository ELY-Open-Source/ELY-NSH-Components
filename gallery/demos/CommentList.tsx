import { View } from "nsh";
import { CommentList } from "ely/social";
import { sample } from "../samples/social";

/** 1868 CommentList: the comments on a post: the count and a top or newest switch over a recycled list that loads more as its end nears. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommentList authors={sample.people} comments={sample.comments} times={sample.comment_times} total={48} loading={false} />
      <CommentList authors={sample.people} comments={sample.comments} times={sample.comment_times} total={5} loading={false} variant="plain" />
    </View>
  );
}
