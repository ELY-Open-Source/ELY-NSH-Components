import { View } from "nsh";
import { WriteReviewForm } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0657 WriteReviewForm: a review of a product: stars on pads, a headline and the review in boxes, refused until it has stars, then sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <WriteReviewForm product={sample.products[0]} max={1000} />
      <WriteReviewForm product={sample.products[0]} max={1000} variant="bars" />
    </View>
  );
}
