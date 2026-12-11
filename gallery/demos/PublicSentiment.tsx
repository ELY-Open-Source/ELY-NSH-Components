import { View } from "nsh";
import { PublicSentiment } from "ely/gov";
import { sample } from "../samples/gov";

/** 2450 PublicSentiment: public sentiment on city matters: the mood over the last days, today's share of each mood, and the latest posts. */
export function Demo() {
  return (
    <View class="gap-6">
      <PublicSentiment moods={sample.mood_days} days={sample.days} authors={sample.post_authors} posts={sample.posts} times={sample.post_times} />
      <PublicSentiment moods={sample.mood_days} days={sample.days} authors={sample.post_authors} posts={sample.posts} times={sample.post_times} variant="area" />
    </View>
  );
}
