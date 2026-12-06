import { View } from "nsh";
import { DropdownMenu } from "ely-nsh";

const items = ["Main out", "Monitors", "Headphones", "Cue"].map((label) => ({ id: label, label, shortcut: "", parent: "", disabled: false }));

export default function DropdownMenuDemo() {
  return (
    <View class="w-full max-w-[320px]">
      <DropdownMenu label="Output" items={items} />
    </View>
  );
}
