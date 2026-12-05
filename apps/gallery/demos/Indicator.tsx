import { View } from "nsh";
import { Indicator } from "ely-nsh";

export default function IndicatorDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Indicator glyph="record" label="Takes inbox" count={3} />
    </View>
  );
}
