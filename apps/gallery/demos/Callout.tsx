import { View } from "nsh";
import { Callout, Text as Body } from "ely-nsh";

export default function CalloutDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Callout trigger="Limiter">
        <Body text="Keep the limiter ceiling at -1 dB for streaming." />
      </Callout>
    </View>
  );
}
