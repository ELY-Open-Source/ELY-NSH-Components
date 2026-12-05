import { View } from "nsh";
import { VStack, Text as Body } from "ely-nsh";

export default function VStackDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <VStack>
        <Body text="Night drive" />
        <Body text="Low tide" />
        <Body text="Static" />
      </VStack>
    </View>
  );
}
