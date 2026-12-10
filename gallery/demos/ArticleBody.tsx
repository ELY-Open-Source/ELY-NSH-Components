import { View } from "nsh";
import { ArticleBody } from "ely/media";
import { sample } from "../samples/media";

/** 1958 ArticleBody: the story itself: its contents in a ruled column marking the part in view, and each part's heading and paragraphs. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArticleBody headings={sample.parts} paragraphs={sample.paragraphs} />
      <ArticleBody headings={sample.parts} paragraphs={sample.paragraphs} current={1} variant="numbered" />
    </View>
  );
}
