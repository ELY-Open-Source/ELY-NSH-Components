import { View } from "nsh";
import { Vectorscope } from "ely/video";

/** 1410 Vectorscope: the vectorscope: the frame's color spread toward each target hue, a zoom, and the skin tone line. */
export function Demo() {
  return (
    <View class="gap-6">
      <Vectorscope values={[42, 14, 9, 18, 22, 36]} />
      <Vectorscope values={[20, 30, 25, 12, 10, 15]} variant="outline" />
    </View>
  );
}
