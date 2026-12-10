import { View } from "nsh";
import { WordCloud } from "ely/education";
import { sample } from "../samples/education";

/** 0963 WordCloud: the words a class answers with: the prompt, each word as a tile sized by how many gave it, and a field to add one's own word. */
export function Demo() {
  return (
    <View class="gap-6">
      <WordCloud prompt={sample.cloud_prompt} words={sample.cloud_words} counts={sample.cloud_counts} />
      <WordCloud prompt={sample.cloud_prompt} words={sample.cloud_words} counts={sample.cloud_counts} variant="outline" />
    </View>
  );
}
