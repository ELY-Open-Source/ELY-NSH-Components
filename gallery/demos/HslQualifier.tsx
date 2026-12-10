import { View } from "nsh";
import { HslQualifier } from "ely/video";

/** 1408 HslQualifier: the qualifier that picks a color range: hue, saturation and lightness ranges, and chips to show the matte or turn it over. */
export function Demo() {
  return (
    <View class="gap-6">
      <HslQualifier ranges={[18, 42, 25, 80, 30, 90]} />
      <HslQualifier ranges={[55, 70, 10, 60, 20, 75]} variant="bar" />
    </View>
  );
}
