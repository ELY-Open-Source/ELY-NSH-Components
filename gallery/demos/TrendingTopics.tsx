import { View } from "nsh";
import { TrendingTopics } from "ely/social";
import { sample } from "../samples/social";

/** 1876 TrendingTopics: what is talked about now: a ranked list of topics, each with its category and post count, and a key for more. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrendingTopics topics={sample.topics} categories={sample.topic_categories} counts={sample.topic_counts} />
      <TrendingTopics topics={sample.topics} categories={sample.topic_categories} counts={sample.topic_counts} variant="rows" />
    </View>
  );
}
