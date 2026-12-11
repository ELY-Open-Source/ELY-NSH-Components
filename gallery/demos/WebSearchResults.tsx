import { View } from "nsh";
import { WebSearchResults } from "ely/ai";
import { sample } from "../samples/ai";

/** 2582 WebSearchResults: what a web search found: the query, then each result with its title as a link, its address and a passage from it. */
export function Demo() {
  return (
    <View class="gap-6">
      <WebSearchResults query={sample.web_query} titles={sample.web_titles} urls={sample.web_urls} snippets={sample.web_snippets} />
      <WebSearchResults query={sample.web_query} titles={sample.web_titles} urls={sample.web_urls} snippets={sample.web_snippets} variant="inline" />
    </View>
  );
}
