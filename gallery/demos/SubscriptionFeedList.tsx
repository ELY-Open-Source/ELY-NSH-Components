import { View } from "nsh";
import { SubscriptionFeedList } from "ely/media";
import { sample } from "../samples/media";

/** 2012 SubscriptionFeedList: new episodes from followed shows: a filter for all, unplayed or saved, the unplayed count, and a list that loads more as its end nears. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubscriptionFeedList titles={sample.episode_titles} details={sample.episode_details} unplayed={7} />
      <SubscriptionFeedList titles={sample.episode_titles} details={sample.episode_details} unplayed={0} done={true} variant="plain" />
    </View>
  );
}
