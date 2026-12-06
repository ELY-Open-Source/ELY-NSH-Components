import { View } from "nsh";
import { HamburgerMenu } from "ely-nsh";

const items = ["Sessions", "Tracks", "Mixer", "Library", "Settings"].map((label) => ({ id: label, label, shortcut: "", parent: "", disabled: false }));

export default function HamburgerMenuDemo() {
  return (
    <View class="w-full max-w-[320px]">
      <HamburgerMenu label="Navigation" items={items} />
    </View>
  );
}
