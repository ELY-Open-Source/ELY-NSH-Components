import { View } from "nsh";
import { RgbLightPicker } from "ely/home";

/** 1504 RgbLightPicker: a color light: the color to pick, and its brightness. */
export function Demo() {
  return (
    <View class="gap-6">
      <RgbLightPicker value="#ff5a1f" level={80} />
      <RgbLightPicker value="#3a7bd5" level={45} variant="compact" />
    </View>
  );
}
