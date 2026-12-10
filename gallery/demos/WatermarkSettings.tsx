import { View } from "nsh";
import { WatermarkSettings } from "ely/video";

/** 1471 WatermarkSettings: the watermark on review copies: its words, where it sits, how strong it is, and a chip to burn in each viewer's name. */
export function Demo() {
  return (
    <View class="gap-6">
      <WatermarkSettings text="Harbour Films — confidential" opacity={30} />
      <WatermarkSettings text="Draft" opacity={60} variant="solid" />
    </View>
  );
}
