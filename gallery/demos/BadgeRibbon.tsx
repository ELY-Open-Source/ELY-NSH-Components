import { View } from "nsh";
import { BadgeRibbon } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0679 BadgeRibbon: a product photo framed with its ribbon set into the edge and its marks, new, sale or a cut, as badges in a row under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <BadgeRibbon src={sample.photos[0]} alt={sample.products[0]} ribbon={sample.ribbons[0]} badges={sample.marks} />
      <BadgeRibbon src={sample.photos[1]} alt={sample.products[1]} ribbon={sample.ribbons[1]} badges={sample.marks} variant="ruler" />
    </View>
  );
}
