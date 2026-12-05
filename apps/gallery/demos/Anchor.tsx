import { Scroll, type ScrollRef, View, type ViewRef } from "nsh";
import { Anchor, Text } from "ely-nsh";

export default function AnchorDemo() {
  let scroll: ScrollRef | undefined;
  let section: ViewRef | undefined;
  const jump = async () => {
    const at = await section?.measure();
    if (!at) throw new Error("anchor: the master bus section is not laid out");
    scroll?.scrollTo({ y: at.bounds.origin.y, animated: true });
    section?.focus();
  };
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Anchor text="Master bus" href="#master-bus" onOpen={jump} />
      <Scroll ref={(r) => (scroll = r)} class="h-40">
        <View class="h-96" />
        <View ref={(r) => (section = r)} accessibilityLabel="Master bus" onPress={() => {}} class="rounded-sm focus:outline focus:outline-ring">
          <Text text="Master bus" variant="heading" />
        </View>
      </Scroll>
    </View>
  );
}
