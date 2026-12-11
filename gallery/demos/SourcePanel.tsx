import { View } from "nsh";
import { SourcePanel } from "ely/ai";
import { sample } from "../samples/ai";

/** 2533 SourcePanel: the sources behind an answer: a count, a filter for web pages and files with how many of each, and the list to open one. */
export function Demo() {
  return (
    <View class="gap-6">
      <SourcePanel titles={sample.source_titles} domains={sample.source_domains} kinds={[0, 0, 1, 0, 1]} />
      <SourcePanel titles={sample.source_titles} domains={sample.source_domains} kinds={[0, 0, 1, 0, 1]} variant="index" />
    </View>
  );
}
