import { View } from "nsh";
import { BrandingSettings } from "ely/saas";
import { sample } from "../samples/saas";

/** 1123 BrandingSettings: a workspace's look: the logo uploaded in a frame, the accent color picked, and a card that previews the name with that color's code. */
export function Demo() {
  return (
    <View class="gap-6">
      <BrandingSettings name={sample.workspace} logo="asset:/gallery/assets/panel.png" color="#ff5a1f" />
      <BrandingSettings name={sample.workspace} logo="" color="#1f6fff" variant="compact" />
    </View>
  );
}
