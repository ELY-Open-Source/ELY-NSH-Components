import { View } from "nsh";
import { RelatedArticles } from "ely/media";
import { sample } from "../samples/media";

/** 1963 RelatedArticles: more on the same story: a numbered list of headlines with their section and age. */
export function Demo() {
  return (
    <View class="gap-6">
      <RelatedArticles headlines={sample.headlines} details={sample.headline_details} />
      <RelatedArticles headlines={sample.headlines} details={sample.headline_details} variant="rows" />
    </View>
  );
}
