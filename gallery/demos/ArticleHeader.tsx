import { View } from "nsh";
import { ArticleHeader } from "ely/media";
import { sample } from "../samples/media";

/** 1957 ArticleHeader: the top of a story: the section tag, the headline over a heavy rule, the standfirst, and the author with the time it was published. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArticleHeader section={sample.sections[0]} headline={sample.headline} standfirst={sample.standfirst} author={sample.authors[0]} time={sample.published} />
      <ArticleHeader section={sample.sections[1]} headline={sample.headline} standfirst={sample.standfirst} author={sample.authors[1]} time={sample.published} variant="display" />
    </View>
  );
}
