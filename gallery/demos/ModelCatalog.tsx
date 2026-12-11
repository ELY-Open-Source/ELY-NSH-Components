import { View } from "nsh";
import { ModelCatalog } from "ely/ai";
import { sample } from "../samples/ai";

/** 2584 ModelCatalog: the models to choose from: the input kinds to filter by, a sort, and a table of models with provider, context window and price. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModelCatalog rows={sample.catalog_rows} kinds={sample.catalog_kinds} />
      <ModelCatalog rows={sample.catalog_rows} kinds={sample.catalog_kinds} variant="striped" />
    </View>
  );
}
