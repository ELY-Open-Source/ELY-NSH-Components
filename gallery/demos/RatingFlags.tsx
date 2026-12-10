import { View } from "nsh";
import { RatingFlags } from "ely/video";

/** 1433 RatingFlags: a clip's star rating and its flag: none, pick or reject. */
export function Demo() {
  return (
    <View class="gap-6">
      <RatingFlags stars={4} flag={1} />
      <RatingFlags stars={1} flag={2} variant="bars" />
    </View>
  );
}
