import { View } from "nsh";
import { ArticleEditor } from "ely/media";
import { sample } from "../samples/media";

/** 2053 ArticleEditor: writing a story: the headline, the standfirst, the body in a formatted editor, the section and tags, and keys to save a draft or send for edit. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArticleEditor headline={sample.headlines[0]} body={sample.story_body} sections={sample.sections} tags={sample.story_tags} />
      <ArticleEditor headline="" body="" sections={sample.sections} tags={[]} variant="floating" />
    </View>
  );
}
