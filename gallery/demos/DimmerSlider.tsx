import { View } from "nsh";
import { DimmerSlider } from "ely/home";

/** 1502 DimmerSlider: a wall dimmer: a tall slider for the level, and a row of lamps that fill with it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DimmerSlider name="Lounge" level={40} />
      <DimmerSlider name="Bedroom" level={15} variant="dot" />
    </View>
  );
}
