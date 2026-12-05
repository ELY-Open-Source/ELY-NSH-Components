import { View } from "nsh";
import { SafeArea, Text as Body } from "ely-nsh";

export default function SafeAreaDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <SafeArea>
        <Body text="Mixer" />
      </SafeArea>
    </View>
  );
}
