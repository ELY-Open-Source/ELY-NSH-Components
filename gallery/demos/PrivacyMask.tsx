import { View } from "nsh";
import { PrivacyMask } from "ely/home";

/** 1553 PrivacyMask: a camera's privacy mask: the picture with and without the mask side by side under a divider, and a switch to turn the mask on. */
export function Demo() {
  return (
    <View class="gap-6">
      <PrivacyMask before="asset:/gallery/assets/take1.png" after="asset:/gallery/assets/take2.png" checked />
      <PrivacyMask before="asset:/gallery/assets/take3.png" after="asset:/gallery/assets/take4.png" variant="fade" />
    </View>
  );
}
