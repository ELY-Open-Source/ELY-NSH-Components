import { View } from "nsh";
import { CitationChips } from "ely/ai";
import { sample } from "../samples/ai";

/** 2532 CitationChips: an answer with its sources: the text, then a numbered chip for each source that opens a card with its title, site and the quoted passage. */
export function Demo() {
  return (
    <View class="gap-6">
      <CitationChips text={sample.cite_text} titles={sample.cite_titles} domains={sample.cite_domains} snippets={sample.cite_snippets} />
      <CitationChips text={sample.cite_text} titles={sample.cite_titles} domains={sample.cite_domains} snippets={sample.cite_snippets} variant="compact" />
    </View>
  );
}
