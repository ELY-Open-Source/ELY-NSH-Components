import { View } from "nsh";
import { NewsFeedPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0426 NewsFeedPanel: headlines streaming in by source and time, unread ones counted on the fresh bar; the scope between all and the watchlist. */
export function Demo() {
  return (
    <View class="gap-6">
      <NewsFeedPanel sources={sample.news_sources} headlines={sample.headlines} times={sample.news_times} unread={3} />
      <NewsFeedPanel sources={sample.news_sources} headlines={sample.headlines} times={sample.news_times} variant="cards" />
    </View>
  );
}
