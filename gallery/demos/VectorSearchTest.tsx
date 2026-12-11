import { View } from "nsh";
import { VectorSearchTest } from "ely/ai";
import { sample } from "../samples/ai";

/** 2573 VectorSearchTest: trying a vector search: a query against a picked collection, the nearest results plotted near the query, and the results with their scores. */
export function Demo() {
  return (
    <View class="gap-6">
      <VectorSearchTest collections={sample.vec_collections} points={[[0, 0.1, 0.2], [1, 0.3, 0.12], [1, 0.22, 0.31], [1, 0.4, 0.28], [2, 0.8, 0.7], [2, 0.7, 0.9]]} results={sample.vec_results} scores={sample.vec_scores} />
      <VectorSearchTest collections={sample.vec_collections} points={[[0, 0.1, 0.2, 4], [1, 0.3, 0.12, 3], [1, 0.22, 0.31, 2], [2, 0.8, 0.7, 1]]} results={sample.vec_results} scores={sample.vec_scores} variant="bubble" />
    </View>
  );
}
