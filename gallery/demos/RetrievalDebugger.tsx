import { View } from "nsh";
import { RetrievalDebugger } from "ely/ai";
import { sample } from "../samples/ai";

/** 2572 RetrievalDebugger: why retrieval found what it found: the query, each chunk's score as a bar against the cut-off, a slider to move the cut-off, and the chunks kept and dropped. */
export function Demo() {
  return (
    <View class="gap-6">
      <RetrievalDebugger query={sample.rag_query} chunks={sample.rag_chunks} scores={[0.86, 0.79, 0.61, 0.44, 0.31]} threshold={0.5} />
      <RetrievalDebugger query={sample.rag_query} chunks={sample.rag_chunks} scores={[0.86, 0.79, 0.61, 0.44, 0.31]} threshold={0.7} variant="stacked" />
    </View>
  );
}
