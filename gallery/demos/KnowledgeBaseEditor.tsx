import { View } from "nsh";
import { KnowledgeBaseEditor } from "ely/saas";
import { sample } from "../samples/saas";

/** 1149 KnowledgeBaseEditor: writing a help article: its title, the section it belongs in, the text in Markdown with a preview, its tags, and whether it is a draft or published. */
export function Demo() {
  return (
    <View class="gap-6">
      <KnowledgeBaseEditor sections={sample.kb_sections} title={sample.articles[0]} text={sample.kb_text} tags={sample.kb_tags} />
      <KnowledgeBaseEditor sections={sample.kb_sections} title="" text="" tags={[]} variant="tabs" />
    </View>
  );
}
