import { View } from "nsh";
import { Frame, Text as Body } from "ely-nsh";

export default function FrameDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Frame label="Monitor">
        <Body text="Cue mix routed to headphones." />
      </Frame>
    </View>
  );
}
