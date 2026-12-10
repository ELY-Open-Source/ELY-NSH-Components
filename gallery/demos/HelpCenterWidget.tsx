import { View } from "nsh";
import { HelpCenterWidget } from "ely/saas";
import { sample } from "../samples/saas";

/** 1140 HelpCenterWidget: help from inside the product: a key that opens a pane with a search, the articles that match with a line on each, and a key to reach a person. */
export function Demo() {
  return (
    <View class="gap-6">
      <HelpCenterWidget articles={sample.articles} summaries={sample.article_summaries} />
      <HelpCenterWidget articles={sample.articles} summaries={sample.article_summaries} variant="ink" />
    </View>
  );
}
