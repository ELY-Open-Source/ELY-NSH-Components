import { View } from "nsh";
import { FeedTabs } from "ely/social";
import { sample } from "../samples/social";

/** 1877 FeedTabs: the views of a feed as numbered segments with their new-post counts, and a key that tunes what the feed shows. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeedTabs tabs={sample.feed_tabs} counts={["12", "3", ""]} current={0} />
      <FeedTabs tabs={sample.feed_tabs} counts={["", "", "40"]} current={2} variant="open" />
    </View>
  );
}
