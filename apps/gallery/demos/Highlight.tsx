import { View } from "nsh";
import { Highlight } from "ely-nsh";

export default function HighlightDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Highlight text="Mute the kick, then solo the kick bus" query="kick" />
    </View>
  );
}
