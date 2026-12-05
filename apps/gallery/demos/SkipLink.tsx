import { View, type ViewRef } from "nsh";
import { SkipLink, Text } from "ely-nsh";

export default function SkipLinkDemo() {
  let content: ViewRef | undefined;
  return (
    <View class="relative w-full max-w-[480px] h-32 gap-9 pt-16">
      <SkipLink text="Skip to content" href="#content" onOpen={() => content?.focus()} />
      <View ref={(r) => (content = r)} accessibilityLabel="Night drive" onPress={() => {}} class="rounded-sm focus:outline focus:outline-ring">
        <Text text="Night drive" />
      </View>
    </View>
  );
}
