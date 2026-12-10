import { View } from "nsh";
import { CommentModeration } from "ely/media";
import { sample } from "../samples/media";

/** 2026 CommentModeration: comments waiting on a creator: a filter for held, reported or all, the chosen comment's thread with reply and resolve, and approve, hide and ban keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommentModeration authors={sample.commenters} comments={sample.held_comments} times={sample.comment_times} />
      <CommentModeration authors={sample.commenters} comments={sample.held_comments} times={sample.comment_times} variant="margin" />
    </View>
  );
}
