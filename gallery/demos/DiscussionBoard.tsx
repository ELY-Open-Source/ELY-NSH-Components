import { View } from "nsh";
import { DiscussionBoard } from "ely/education";
import { sample } from "../samples/education";

/** 0964 DiscussionBoard: a course forum thread: the topic, a sort by newest or most replied, the posts with their authors and times, a key that shows new ones, and a box to post a reply. */
export function Demo() {
  return (
    <View class="gap-6">
      <DiscussionBoard topic={sample.forum_topic} authors={sample.forum_authors} posts={sample.forum_posts} times={sample.forum_times} unread={2} />
      <DiscussionBoard topic={sample.forum_topic} authors={sample.forum_authors} posts={sample.forum_posts} times={sample.forum_times} unread={0} variant="cards" />
    </View>
  );
}
