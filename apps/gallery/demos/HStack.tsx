import { View } from "nsh";
import { HStack, Text as Body } from "ely-nsh";

export default function HStackDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <HStack>
        <Body text="Play" />
        <Body text="Stop" />
        <Body text="Record" />
      </HStack>
    </View>
  );
}
