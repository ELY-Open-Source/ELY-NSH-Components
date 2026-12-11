import { View } from "nsh";
import { EntityGraph } from "ely/ai";
import { sample } from "../samples/ai";

/** 2580 EntityGraph: entities and how they relate: a search, the entities plotted by kind and how linked they are, and each relation as subject, relation and object. */
export function Demo() {
  return (
    <View class="gap-6">
      <EntityGraph kinds={sample.entity_kinds} points={[[0, 0.2, 0.6, 5], [0, 0.35, 0.4, 2], [1, 0.7, 0.5, 6], [2, 0.5, 0.15, 3], [2, 0.85, 0.85, 1]]} relations={sample.entity_relations} />
      <EntityGraph kinds={sample.entity_kinds} points={[[0, 0.2, 0.6], [0, 0.35, 0.4], [1, 0.7, 0.5], [2, 0.5, 0.15], [2, 0.85, 0.85]]} relations={sample.entity_relations} variant="scatter" />
    </View>
  );
}
