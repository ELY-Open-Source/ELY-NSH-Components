import { View } from "nsh";
import { ReturnsQueue } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0701 ReturnsQueue: returns waiting on the shop as a table; a row opens its reason and photos below, with keys to approve the refund or reject it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReturnsQueue rows={sample.returns} photos={sample.photos} notes={sample.return_notes} />
      <ReturnsQueue rows={sample.returns} photos={sample.photos} notes={sample.return_notes} variant="striped" />
    </View>
  );
}
