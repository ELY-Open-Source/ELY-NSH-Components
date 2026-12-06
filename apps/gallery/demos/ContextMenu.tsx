import { View } from "nsh";
import { ContextMenu, Text } from "ely-nsh";

const items = ["Solo", "Mute", "Rename", "Delete"].map((label) => ({ id: label, label, shortcut: "", parent: "", disabled: false }));

export default function ContextMenuDemo() {
  return (
    <ContextMenu label="Channel 3" items={items}>
      <View class="w-full max-w-[480px] items-center justify-center" style={{ height: 160 }}>
        <Text text="Channel 3" />
      </View>
    </ContextMenu>
  );
}
