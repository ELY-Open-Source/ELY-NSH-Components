import { View } from "nsh";
import { MaskTool } from "ely/video";

/** 1414 MaskTool: a mask on the picture: the shape to draw, its feather and opacity, and a chip to turn it over. */
export function Demo() {
  return (
    <View class="gap-6">
      <MaskTool feather={24} opacity={100} />
      <MaskTool feather={80} opacity={60} variant="solid" />
    </View>
  );
}
