import { View } from "nsh";
import { HStack, Spacer, Text as Body } from "ely-nsh";

export default function SpacerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <HStack>
        <Body text="Takes" />
        <Spacer />
        <Body text="12" />
      </HStack>
    </View>
  );
}
