import { View } from "nsh";
import { TransferReview } from "ely/banking";
import { sample } from "../samples/banking";

/** 0497 TransferReview: the last look before money leaves: the amount large, every term listed, a warning that it cannot be recalled, a held key to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferReview amount={sample.review_amount} terms={sample.review_terms} />
      <TransferReview amount={sample.review_amount} terms={sample.review_terms} variant="ink" />
    </View>
  );
}
