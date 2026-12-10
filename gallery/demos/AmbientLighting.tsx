import { View } from "nsh";
import { AmbientLighting } from "ely/car";

/** 1669 AmbientLighting: the cabin light: the color from the theme's swatches, the brightness, and a switch to pulse with the music. */
export function Demo() {
  return (
    <View class="gap-6">
      <AmbientLighting color={2} level={60} checked />
      <AmbientLighting color={5} level={20} variant="strip" />
    </View>
  );
}
