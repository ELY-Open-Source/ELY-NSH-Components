import { View } from "nsh";
import { CollectionRow } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0618 CollectionRow: a themed collection as a row of product cards that scrolls sideways, its name and a view-all link above. */
export function Demo() {
  return (
    <View class="gap-6">
      <CollectionRow title={sample.campaigns[0]} names={sample.products} photos={sample.photos} prices={sample.prices} />
      <CollectionRow title={sample.campaigns[1]} names={sample.products} photos={sample.photos} prices={sample.prices} variant="rail" />
    </View>
  );
}
