import { View } from "nsh";
import { PhotoReviewUpload } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0658 PhotoReviewUpload: photos added to a review: dropped or browsed into a plate, each upload shown with its share sent, a failed one retried. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhotoReviewUpload files={sample.review_photos} progress={[1, 0.6, 0]} states={[2, 1, 3]} />
      <PhotoReviewUpload files={sample.review_photos} progress={[1, 0.6, 0]} states={[2, 1, 3]} variant="strip" />
    </View>
  );
}
