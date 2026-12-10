import { View } from "nsh";
import { EducationArticleCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0830 EducationArticleCard: a health article to read: its picture, title and summary, the topic and reading time above, a key to read it, and a chip to save it for later. */
export function Demo() {
  return (
    <View class="gap-6">
      <EducationArticleCard title={sample.articles[0]} summary={sample.article_summaries[0]} src={sample.photos[1]} minutes={4} topic={sample.topics[0]} />
      <EducationArticleCard title={sample.articles[1]} summary={sample.article_summaries[1]} src={sample.photos[2]} minutes={7} topic={sample.topics[1]} variant="bleed" />
    </View>
  );
}
