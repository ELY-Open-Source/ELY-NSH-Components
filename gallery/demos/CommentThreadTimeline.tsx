import { View } from "nsh";
import { CommentThreadTimeline } from "ely/video";
import { sample } from "../samples/video";

/** 1466 CommentThreadTimeline: comments along the cut: a rail with a mark at each comment, and the thread of the one chosen with reply and resolve. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommentThreadTimeline duration={180} marks={sample.comment_marks} authors={sample.comment_authors} comments={sample.comments} times={sample.comment_times} />
      <CommentThreadTimeline duration={180} marks={sample.comment_marks} authors={sample.comment_authors} comments={sample.comments} times={sample.comment_times} variant="margin" />
    </View>
  );
}
