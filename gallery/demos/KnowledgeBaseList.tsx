import { View } from "nsh";
import { KnowledgeBaseList } from "ely/ai";
import { sample } from "../samples/ai";

/** 2569 KnowledgeBaseList: the knowledge bases: totals of bases, documents and chunks, each base with its documents and last update, and a key to make a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <KnowledgeBaseList names={sample.kb_names} notes={sample.kb_notes} totals={sample.kb_totals} />
      <KnowledgeBaseList names={sample.kb_names} notes={sample.kb_notes} totals={sample.kb_totals} variant="index" />
    </View>
  );
}
