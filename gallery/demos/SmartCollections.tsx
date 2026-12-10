import { View } from "nsh";
import { SmartCollections } from "ely/video";
import { sample } from "../samples/video";

/** 1432 SmartCollections: collections that fill themselves: the saved ones with their clip count, and the rules of the one open. */
export function Demo() {
  return (
    <View class="gap-6">
      <SmartCollections collections={sample.collections} counts={sample.collection_counts} fields={sample.clip_fields} />
      <SmartCollections collections={sample.collections} counts={sample.collection_counts} fields={sample.clip_fields} variant="index" />
    </View>
  );
}
