import { View } from "nsh";
import { LedIndicator } from "ely-nsh";

export default function LedIndicatorDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <LedIndicator label="Clip" status="error" />
    </View>
  );
}
