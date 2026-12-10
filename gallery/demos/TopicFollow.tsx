import { View } from "nsh";
import { TopicFollow } from "ely/media";
import { sample } from "../samples/media";

/** 1974 TopicFollow: the topics a reader follows: chips to follow or drop each, a count of those followed, and a notice when one is added. */
export function Demo() {
  return (
    <View class="gap-6">
      <TopicFollow topics={sample.topics} followed={sample.followed} />
      <TopicFollow topics={sample.topics} followed={sample.followed} variant="accent" />
    </View>
  );
}
