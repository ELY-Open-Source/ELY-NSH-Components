import { View } from "nsh";
import { ColorTempSlider } from "ely/home";

/** 1503 ColorTempSlider: a light's white from warm to cool: the color temperature to drag, and keys for warm, neutral and daylight. */
export function Demo() {
  return (
    <View class="gap-6">
      <ColorTempSlider kelvin={3000} />
      <ColorTempSlider kelvin={5000} variant="solid" />
    </View>
  );
}
