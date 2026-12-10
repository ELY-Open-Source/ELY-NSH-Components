import { View } from "nsh";
import { TaxonomyManager } from "ely/media";
import { sample } from "../samples/media";

/** 2065 TaxonomyManager: the site's sections and topics as an outline: each with its story count, a field to add a topic, and the topic chosen with keys to rename or merge it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaxonomyManager terms={sample.terms} depths={[0, 1, 1, 0, 1, 1, 0]} counts={[412, 120, 98, 388, 141, 77, 260]} />
      <TaxonomyManager terms={sample.terms} depths={[0, 1, 1, 0, 1, 1, 0]} counts={[412, 120, 98, 388, 141, 77, 260]} variant="outline" />
    </View>
  );
}
