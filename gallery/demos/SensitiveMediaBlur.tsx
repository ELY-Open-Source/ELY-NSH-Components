import { View } from "nsh";
import { SensitiveMediaBlur } from "ely/social";
import { sample } from "../samples/social";

/** 1947 SensitiveMediaBlur: a picture that may upset, laid under a hatched veil with why it is hidden and a view key; a switch shows such pictures always. */
export function Demo() {
  return (
    <View class="gap-6">
      <SensitiveMediaBlur src={sample.photo} reason={sample.warning_reason} />
      <SensitiveMediaBlur src={sample.photo} reason={sample.warning_reason} variant="dim" />
    </View>
  );
}
