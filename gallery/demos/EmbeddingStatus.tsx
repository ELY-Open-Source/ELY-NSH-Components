import { View } from "nsh";
import { EmbeddingStatus } from "ely/ai";
import { sample } from "../samples/ai";

/** 2571 EmbeddingStatus: embedding a knowledge base: a ring for the share embedded, the documents, chunks, vectors and failures, a lamp while it runs, and a key to embed again. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmbeddingStatus done={6120} total={9812} figures={sample.embed_figures} running />
      <EmbeddingStatus done={9812} total={9812} figures={sample.embed_figures_done} variant="segments" />
    </View>
  );
}
