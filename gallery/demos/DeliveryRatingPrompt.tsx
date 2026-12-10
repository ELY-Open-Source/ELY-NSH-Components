import { View } from "nsh";
import { DeliveryRatingPrompt } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0664 DeliveryRatingPrompt: rating a delivery: stars for the courier, quick tags for what went well or wrong, sent with a key and thanked in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliveryRatingPrompt courier={sample.courier} />
      <DeliveryRatingPrompt courier={sample.courier} variant="bars" size="large" />
    </View>
  );
}
